//! The Shape Data that the words of draw.io's BPMN palette give an instance of a BPMN master at the open.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, RowKey, SectionKey, Sheet};
use diacraft_mxfile::library;
use diacraft_mxfile::library::bpmn_words::{self, Element, Field};

use super::super::{Mark, Marks, Prepared, user_text};
use crate::solutions::process::drawio_rows::{RowValue, writes};
use crate::stencil::hooks::{TriggerPair, taking};

/// What a marked shape needs for its Shape Data: what it is, and the sheet of its master's shape.
pub(super) type Data = Option<(Element, Arc<Sheet>)>;

/// What the shape of `mark` needs, if it is a BPMN shape whose words say anything of its kind.
pub(super) fn of(doc: &Document, marks: &Marks, mark: &Mark, masters: &[Option<Prepared>]) -> Data {
    let (_, name) = marks.keys.get(mark.key)?;
    let element = bpmn_words::element_of(name, marks.targets.get(mark.target)?)?;
    let master = doc.master(masters.get(mark.target)?.as_ref()?.id)?;
    let shape = master.shapes.iter().find(|shape| !shape.del)?;
    Some((element, Arc::clone(&shape.sheet)))
}

/// Writes to `sheet`, the instance, what its kept words say. A trigger that the event's type may not have writes none, and a row the master lacks is not made.
pub(super) fn write(sheet: &mut Sheet, data: &Data) {
    let Some((element, master)) = data else { return };
    let Some(kept) = user_text(sheet, library::VALUES_ROW) else { return };
    let said = bpmn_words::said(*element, &kept);
    let collapsed = said.iter().any(|(field, _)| *field == Field::Collapsed);
    for &(field, word) in &said {
        match field {
            // A task type is a Task's alone.
            Field::TaskType if collapsed => {}
            Field::Trigger => write_trigger(sheet, master, &said, word),
            _ => writes(field, word).into_iter().for_each(|(row, value)| put(sheet, master, row, value)),
        }
    }
}

/// Writes the trigger `word` to the rows that hold one, where the event's type, the one the words give or the master's, may have it.
fn write_trigger(sheet: &mut Sheet, master: &Sheet, said: &[(Field, &'static str)], word: &'static str) {
    let said_kind = said.iter().find(|(field, _)| *field == Field::EventType).map(|(_, kind)| (*kind).to_owned());
    let held_kind = || cell_of(master, TriggerPair::TYPE).and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned());
    if !said_kind.or_else(held_kind).is_some_and(|kind| TriggerPair::allows(&kind, word)) {
        return;
    }
    for row in taking(|row| cell_of(master, row).map(|cell| cell.formula.text().map(str::to_owned))) {
        put(sheet, master, row, RowValue::Word(word));
    }
}

/// Writes `value` to the row `row` of the instance.
fn put(sheet: &mut Sheet, master: &Sheet, row: &str, value: RowValue) {
    if cell_of(master, row).is_none() {
        return;
    }
    let cell = match value {
        RowValue::Word(word) => Cell::text_constant(word),
        // As Shape Data keeps a truth value: a constant, not a formula.
        RowValue::Truth(on) => Cell::text_constant(if on { "1" } else { "0" }).with_unit("BOOL"),
    };
    // A sheet that has no room for the row keeps its master's value, and the save the file's word.
    sheet.set_cell(&CellAddr::in_row("Property", None, RowKey::name(row), "Value"), cell).ok();
}

/// The `Value` cell of the Shape Data row `row` of a sheet.
fn cell_of<'a>(sheet: &'a Sheet, row: &str) -> Option<&'a Cell> {
    let section = sheet.section(&SectionKey::new("Property", None))?;
    let found = section.rows.iter().find(|held| !held.del && held.name.as_deref() == Some(row))?;
    found.cells.get("Value")
}
