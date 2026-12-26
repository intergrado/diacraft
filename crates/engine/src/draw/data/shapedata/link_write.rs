//! What linking writes to the Shape Data of shapes: the fields it makes and the values it gives the ones there are.
//! A value of a BPMN shape's trigger, type of event or type of activity takes the rows that go with it (`stencil::hooks::followed`).

use diacraft_calc::SetatrefTarget;
use diacraft_doc::{Cell, CellAddr, CellEdit, CellWrite, Document, FormulaSlot, ShapeRef, SheetRef, Value, WriteOrigin, WriteOutcome};

use super::{Kind, LinkedValue, Problem, Write, cell_write, finish_cells, value_end};
use crate::stencil::hooks::{Keep, TriggerNotes, concerns, followed, keep};

/// A field linking makes: the row `row` with the cells it writes.
#[derive(Debug)]
pub(crate) struct NewField {
    pub row: String,
    pub label: String,
    pub kind: Kind,
    pub value: LinkedValue,
    pub calendar: u32,
    /// The tag of the field's `LangID`.
    pub language: String,
}

/// What linking writes to one field of a shape.
#[derive(Debug)]
pub(crate) enum LinkWrite {
    /// A field linking makes.
    Make(NewField),
    /// A field the shape has takes the value of the column and is marked as linked. `formula` is its `Value` cell's: `SETATREF` writes the cell it names.
    Fill { row: String, value: LinkedValue, formula: Option<String> },
    /// The heading of the column changed.
    Label { row: String, label: String },
    /// The type of the column changed.
    Type { row: String, kind: Kind },
    /// The language of the column changed.
    Language { row: String, tag: String },
    /// The calendar of the column changed.
    Calendar { row: String, calendar: u32 },
}

/// What a write of linked values left for a `GUARD` (`docs/commands/data.md`, `data.link`), and what it could not keep.
#[derive(Clone, Debug, Default)]
pub(crate) struct Left {
    /// How many cells were left.
    pub values: usize,
    /// How many shapes took none of the values asked.
    pub shapes: usize,
    /// The events whose type lacks a trigger, and those that have their kept trigger again.
    pub triggers: TriggerNotes,
}

/// The units to put on the `Value` cells of a shape after a batch of writes, as `(write, row, unit)`: `write` is the place of the value's write in the batch.
type Units = Vec<(usize, String, Option<String>)>;

/// Writes what linking asks for to the shapes of page `page`, each given by where it is, as one batch: the new rows, the values with their units, and the cells
/// that read them worked out again. A value, a heading, a type, a language or a calendar that a `GUARD` holds is left, as a data refresh leaves it; the rest is written. → what was
/// left.
pub(crate) fn write_linked(doc: &mut Document, page: u32, shapes: &[(ShapeRef, Vec<LinkWrite>)]) -> Result<Left, Problem> {
    let mut writes: Vec<Write> = Vec::new();
    let mut patches: Vec<(&ShapeRef, Units)> = Vec::new();
    // The value writes of each shape, as places in the batch.
    let mut asked: Vec<Vec<usize>> = Vec::with_capacity(shapes.len());
    let mut triggers = TriggerNotes::default();
    // What each shape that is given an event's rows is to keep.
    let mut memories = Vec::new();
    for (at, wanted) in shapes {
        let sheet = SheetRef::Shape(at.clone());
        let mut units = Units::new();
        let mut values = Vec::new();
        for write in wanted {
            match write {
                LinkWrite::Make(field) => made_row(&mut writes, &sheet, field),
                LinkWrite::Fill { row, value, formula } => {
                    values.extend(put_value(doc, &sheet, (row.as_str(), value, formula.as_deref()), &mut writes, &mut units));
                    writes.push(cell_write(&sheet, row, "DataLinked", CellEdit::Value(Value::from_text("1")), WriteOrigin::AutomationForce));
                }
                LinkWrite::Label { row, label } => {
                    writes.push(cell_write(&sheet, row, "Label", CellEdit::Value(Value::from_text(label)), WriteOrigin::DataRefresh));
                }
                LinkWrite::Type { row, kind } => {
                    let code = kind.code().to_string();
                    writes.push(cell_write(&sheet, row, "Type", CellEdit::Value(Value::from_text(&code)), WriteOrigin::DataRefresh));
                }
                LinkWrite::Language { row, tag } => {
                    writes.push(cell_write(&sheet, row, "LangID", CellEdit::Value(Value::from_text(tag)), WriteOrigin::DataRefresh));
                }
                LinkWrite::Calendar { row, calendar } => {
                    let number = calendar.to_string();
                    writes.push(cell_write(&sheet, row, "Calendar", CellEdit::Value(Value::from_text(&number)), WriteOrigin::DataRefresh));
                }
            }
        }
        memories.push((at, follow(doc, &sheet, wanted, &mut triggers, &mut writes, &mut units)));
        if !units.is_empty() {
            patches.push((at, units));
        }
        asked.push(values);
    }
    if writes.is_empty() {
        return Ok(Left { triggers, ..Left::default() });
    }
    let touched: Vec<(SheetRef, CellAddr)> = writes.iter().map(|(s, w)| (s.clone(), w.addr.clone())).collect();
    let outcomes = doc.write_batch(writes).map_err(Problem::from)?;
    for (at, memory) in &memories {
        keep(doc, at, memory)?;
    }
    let kept = |place: usize| outcomes.get(place) == Some(&WriteOutcome::Skipped);
    for (at, units) in patches {
        finish_cells(doc, at, units.into_iter().filter(|u| !kept(u.0)).map(|(_, row, unit)| (row, unit)).collect())?;
    }
    crate::draw::settle::settle_cells(doc, page, touched)?;
    Ok(Left {
        values: outcomes.iter().filter(|&&o| o == WriteOutcome::Skipped).count(),
        shapes: asked.iter().filter(|values| !values.is_empty() && values.iter().all(|&place| kept(place))).count(),
        triggers,
    })
}

/// Writes `value` into the `Value` of the row, or into the cell that its `formula`'s `SETATREF` names, as a data refresh writes, so a `GUARD` holds. → the place of the
/// write in the batch, none where it goes nowhere.
fn put_value(
    doc: &Document,
    sheet: &SheetRef,
    (row, value, formula): (&str, &LinkedValue, Option<&str>),
    writes: &mut Vec<Write>,
    units: &mut Units,
) -> Option<usize> {
    let place = writes.len();
    match value_end(doc, sheet, row, formula) {
        SetatrefTarget::Cell(other, addr) => {
            writes.push((other, CellWrite { addr, edit: CellEdit::Cell(value_cell(value)), origin: WriteOrigin::DataRefresh }));
        }
        SetatrefTarget::Nowhere => return None,
        SetatrefTarget::Not => {
            units.push((place, row.to_owned(), value.0.u.clone()));
            writes.push(cell_write(sheet, row, "Value", CellEdit::Value(Value::from_text(&value.0.v)), WriteOrigin::DataRefresh));
        }
    }
    Some(place)
}

/// The rows that go with the values `wanted` gives a BPMN shape, written after them in the same batch and not marked as linked. → what the shape is to keep of its
/// trigger. A shape given no value that takes rows with it is not asked what it is.
fn follow(doc: &Document, sheet: &SheetRef, wanted: &[LinkWrite], triggers: &mut TriggerNotes, writes: &mut Vec<Write>, units: &mut Units) -> Keep {
    let fills: Vec<(&str, &str)> = wanted
        .iter()
        .filter_map(|write| match write {
            LinkWrite::Fill { row, value, .. } if concerns(row) => Some((row.as_str(), value.0.v.as_str())),
            _ => None,
        })
        .collect();
    if fills.is_empty() {
        return Keep::AsItIs;
    }
    let given = |name: &str| fills.iter().rev().find(|(row, _)| row.eq_ignore_ascii_case(name)).map(|&(_, word)| word.to_owned());
    let (rows, what) = followed(doc, sheet, &given, triggers);
    for following in rows {
        let value = LinkedValue::new(following.kind, Some(&following.word), None, None);
        put_value(doc, sheet, (following.row, &value, following.formula.as_deref()), writes, units);
    }
    what
}

fn value_cell(value: &LinkedValue) -> Cell {
    let cell = Cell::constant(Value::from_text(&value.0.v));
    match &value.0.u {
        Some(unit) => cell.with_unit(unit),
        None => cell,
    }
}

/// The cells of a row linking makes: the value with its type's unit, the heading, the type, `DataLinked` 1 and the language, and six cells that say `No Formula`, so the row takes
/// nothing from a master's row of the same name.
fn made_row(writes: &mut Vec<Write>, sheet: &SheetRef, field: &NewField) {
    let text = |t: &str| Cell::constant(Value::from_text(t));
    let blocked = |t: &str| Cell { formula: FormulaSlot::NoFormula, value: Some(Value::from_text(t)), ..Cell::default() };
    let mut put = |cell: &str, c: Cell| writes.push(cell_write(sheet, &field.row, cell, CellEdit::Cell(c), WriteOrigin::AutomationForce));
    put("Value", value_cell(&field.value));
    put("Label", text(&field.label));
    put("Type", text(&field.kind.code().to_string()));
    put("DataLinked", text("1"));
    put("LangID", text(&field.language));
    for (cell, t) in [("Prompt", ""), ("Format", ""), ("SortKey", ""), ("Invisible", "0"), ("Verify", "0")] {
        put(cell, blocked(t));
    }
    put("Calendar", blocked(&field.calendar.to_string()));
}
