//! The shape numbers of the masters as a file is given them: none under 4.
//!
//! The program that opens a VSDX file leaves out, with no message, an instance of a master whose shapes are numbered from 1, and the shape that holds it. So a master
//! with a shape numbered under 4 is written with every one of its shape numbers raised by one amount, 1 becoming 5, and what names one of them follows: `Sheet.<id>!`
//! in a formula of the master, the ends of its connects, the `User` rows that hold a shape's number, a name `Sheet.<id>`, and the `MasterShape` of each member of an
//! instance. A number that none of its shapes has goes on naming none, also where a shape is given that number. A master numbered from 4 keeps its numbers, and so does every master of a file that cannot take the change. A shape whose `ID` is no number, or that has none, is not numbered under 4: it
//! stays as the file has it, also beside shapes that are given other numbers. The drawing the caller keeps is not changed.

mod numbers;
mod raise;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Connect, Connects, Document, FormulaSlot, Master, SHAPE_ID_ROWS, Shape, ShapeList, Sheet, Value};
use diacraft_formula::{may_name_a_sheet, qualifier_chains, sheet_id};

use crate::pages::follow::each_shape;
use crate::pages::place::shape_mut;
use crate::write::trees::build::has_a_number;
use crate::write::{WriteError, Written};

use numbers::Numbers;
use raise::LOWEST_SHOWN;

/// What a save says when it could not give a master other numbers.
const KEPT_NUMBERS: &str = "a master with a shape numbered under 4 kept its numbers, because this file cannot take the change: another program may leave out what is made from that master";

/// Saves `doc` by `save` with no shape of a master numbered under [`LOWEST_SHOWN`]. A save into a file that cannot take the change (two pages on one part, which show a member of the master) is made with
/// the numbers as they are and says so: a drawing is never refused for them.
pub(super) fn saved(doc: &Document, save: impl Fn(&Document) -> Result<Written, WriteError>) -> Result<Written, WriteError> {
    let Some(numbered) = numbered(doc) else { return save(doc) };
    match save(&numbered) {
        Ok(mut written) => {
            // The caller's check of the file compares it with the drawing as numbered (a save into a file that gave it further forms has said so).
            if written.as_written.is_none() {
                written.as_written = Some(numbered);
            }
            Ok(written)
        }
        Err(WriteError::Unsupported(_) | WriteError::Mismatch(_)) => {
            let mut written = save(doc)?;
            written.warnings.push(KEPT_NUMBERS.to_owned());
            Ok(written)
        }
        Err(refused) => Err(refused),
    }
}

/// The drawing `doc` with no shape of a master numbered under [`LOWEST_SHOWN`], or `None` when none is (the common case, which copies nothing).
fn numbered(doc: &Document) -> Option<Document> {
    let mut out: Option<Document> = None;
    // The numbers of each master an instance can name: of two masters with one `ID`, the first.
    let mut by_id: HashMap<u32, Numbers> = HashMap::new();
    let mut seen = HashSet::new();
    for (at, master) in doc.masters.iter().enumerate() {
        let first = seen.insert(master.id);
        let Some(numbers) = numbers_of(&master.shapes) else { continue };
        if let Some(slot) = out.get_or_insert_with(|| doc.clone()).masters.get_mut(at) {
            renumber_master(Arc::make_mut(slot), &numbers);
        }
        if first {
            by_id.insert(master.id, numbers);
        }
    }
    let mut out = out?;
    follow_instances(&mut out, &by_id);
    Some(out)
}

/// `master` with the shape numbers a save gives it, or `None` for one that keeps its own.
pub fn numbered_as_saved(master: &Master) -> Option<Master> {
    let numbers = numbers_of(&master.shapes)?;
    let mut out = master.clone();
    renumber_master(&mut out, &numbers);
    Some(out)
}

/// Whether a shape of the list, or of a group in it, is numbered under [`LOWEST_SHOWN`].
pub(super) fn starts_too_low(shapes: &ShapeList) -> bool {
    lowest(shapes).is_some_and(|low| low < LOWEST_SHOWN)
}

/// The lowest `ID` of the shapes that have a number. A deleted-member marker is no shape.
fn lowest(shapes: &ShapeList) -> Option<u32> {
    let mut low: Option<u32> = None;
    each_shape(shapes, |_, shape| {
        if is_numbered(shape) {
            low = Some(low.map_or(shape.id, |held| held.min(shape.id)));
        }
    });
    low
}

/// Whether the shape has a number that a save may change.
fn is_numbered(shape: &Shape) -> bool {
    !shape.del && has_a_number(shape)
}

/// The new numbers of the shapes of a master that starts too low ([`Numbers::raised`]). `None` for a master that keeps its numbers.
fn numbers_of(shapes: &ShapeList) -> Option<Numbers> {
    if !starts_too_low(shapes) {
        return None;
    }
    let mut held = HashSet::new();
    each_shape(shapes, |_, shape| {
        if is_numbered(shape) {
            held.insert(shape.id);
        }
    });
    Numbers::raised(held)
}

/// Gives the shapes of `master` their new numbers, and what in the master names one of them.
fn renumber_master(master: &mut Master, numbers: &Numbers) {
    let cells = followed_cells(&master.sheet, numbers);
    write_cells(&mut master.sheet, cells);
    master.connects = followed_connects(&master.connects, numbers);
    // A row that glues nothing and names a shape whose number changes is dropped: left, it names another shape.
    diacraft_doc::formula_glue::drop_naming(&mut master.ext, &|id| numbers.after(id).is_some());
    let mut paths = Vec::new();
    each_shape(&master.shapes, |path, _| paths.push(path.to_vec()));
    for path in paths {
        let Some(shape) = shape_mut(&mut master.shapes, &path) else { continue };
        let cells = followed_cells(&shape.sheet, numbers);
        write_cells(&mut shape.sheet, cells);
        if let Some(new) = numbers.after(shape.id).filter(|_| is_numbered(shape)) {
            follow_name(&mut shape.name, shape.id, new);
            follow_name(&mut shape.name_u, shape.id, new);
            shape.id = new;
        }
    }
}

/// Gives each member of an instance of a renumbered master the new number of the shape it stands for (`MasterShape`), a deleted member too. One that stands for none goes on doing so.
fn follow_instances(doc: &mut Document, by_id: &HashMap<u32, Numbers>) {
    for at in 0..doc.pages.len() {
        let Some(page) = doc.pages.get(at) else { continue };
        let found = members_of(&page.shapes, by_id);
        if found.is_empty() {
            continue;
        }
        let Some(slot) = doc.pages.get_mut(at) else { continue };
        let page = Arc::make_mut(slot);
        for (path, new) in found {
            if let Some(shape) = shape_mut(&mut page.shapes, &path) {
                shape.master_shape = Some(new);
            }
        }
    }
}

/// Where each shape is whose `MasterShape` is to say another number, and that number.
fn members_of(shapes: &ShapeList, by_id: &HashMap<u32, Numbers>) -> Vec<(Vec<u32>, u32)> {
    let mut found = Vec::new();
    // For each shape above the one looked at, the master its members look their `MasterShape` up in: the nearest `Master`.
    let mut above: Vec<Option<u32>> = Vec::new();
    each_shape(shapes, |path, shape| {
        above.truncate(path.len().saturating_sub(1));
        let outer = above.last().copied().flatten();
        // `MasterShape` is not read beside `Master`.
        if shape.master.is_none()
            && let (Some(old), Some(master)) = (shape.master_shape, outer)
            && let Some(new) = by_id.get(&master).and_then(|numbers| numbers.after(old))
        {
            found.push((path.to_vec(), new));
        }
        above.push(shape.master.or(outer));
    });
    found
}

/// The cells of `sheet` that say another number after the raise, as they are to be: a formula's `Sheet.<id>!`, and the number in a row of [`SHAPE_ID_ROWS`].
fn followed_cells(sheet: &Sheet, numbers: &Numbers) -> Vec<(CellAddr, Cell)> {
    let mut out: Vec<(CellAddr, Cell)> = Vec::new();
    for (name, cell) in &sheet.cells {
        if let Some(next) = followed_formula(cell, numbers) {
            out.push((CellAddr::direct(name.as_str()), next));
        }
    }
    for section in sheet.sections.iter().filter(|section| !section.del) {
        for (name, cell) in &section.cells {
            if let Some(next) = followed_formula(cell, numbers) {
                out.push((CellAddr::in_section(section.name.as_str(), section.ix, name.as_str()), next));
            }
        }
        for row in section.rows.iter().filter(|row| !row.del) {
            let Some(key) = row.key(section.name.as_str()) else { continue };
            let tie = section.name.as_str() == "User" && row.name.as_deref().is_some_and(|name| SHAPE_ID_ROWS.contains(&name));
            for (name, cell) in &row.cells {
                let next = followed_formula(cell, numbers).or_else(|| (tie && name.as_str() == "Value").then(|| followed_number(cell, numbers))?);
                if let Some(next) = next {
                    out.push((CellAddr::in_row(section.name.as_str(), section.ix, key.clone(), name.as_str()), next));
                }
            }
        }
    }
    out
}

/// The cell with its formula naming the shapes by their new numbers; `None` when it stays as it is.
fn followed_formula(cell: &Cell, numbers: &Numbers) -> Option<Cell> {
    let FormulaSlot::Local(formula) = &cell.formula else { return None };
    let source = followed_text(&formula.source, numbers)?;
    let mut next = cell.clone();
    next.formula = Cell::with_formula(&source, None).formula;
    Some(next)
}

/// `source` with each `Sheet.<id>!` saying the number it has after the raise, and every other byte kept; `None` when none changes, and for a formula that
/// does not parse.
fn followed_text(source: &str, numbers: &Numbers) -> Option<String> {
    if !may_name_a_sheet(source) {
        return None;
    }
    let mut out = String::with_capacity(source.len());
    let mut copied = 0_usize;
    // Only the first qualifier of a chain names a shape of this master: one after another qualifier is read on the sheet that one names.
    for chain in qualifier_chains(source).ok()? {
        let Some((start, end, id)) = chain.first().and_then(Option::as_ref).and_then(|first| sheet_id(source, first)) else { continue };
        let Some(new) = numbers.after(id).filter(|_| start >= copied) else { continue };
        out.push_str(source.get(copied..start)?);
        out.push_str(&new.to_string());
        copied = end;
    }
    if copied == 0 {
        return None;
    }
    out.push_str(source.get(copied..)?);
    Some(out)
}

/// The cell of a row that holds a shape's number, naming the shape by its new number; `None` when the row's formula says where it points itself, or the number stays.
fn followed_number(cell: &Cell, numbers: &Numbers) -> Option<Cell> {
    if matches!(&cell.formula, FormulaSlot::Local(formula) if formula.source.trim().parse::<f64>().is_err()) {
        return None;
    }
    let held = cell.value.as_ref()?.number().filter(|held| held.fract() == 0.0)?;
    let new = numbers.after(held.to_string().parse().ok()?)?;
    Some(Cell { formula: FormulaSlot::Absent, value: Some(Value::from_text(&new.to_string())), error: None, ..cell.clone() })
}

/// Puts `cells` in the sheet, which is copied only when there is one to put.
fn write_cells(sheet: &mut Arc<Sheet>, cells: Vec<(CellAddr, Cell)>) {
    if cells.is_empty() {
        return;
    }
    let sheet = Arc::make_mut(sheet);
    for (addr, cell) in cells {
        // The cell is there, found at this address in a row and a section that are not deleted, so the sheet takes it.
        let _ = sheet.set_cell(&addr, cell);
    }
}

/// The connects with each end naming its shape by the new number.
fn followed_connects(connects: &Connects, numbers: &Numbers) -> Connects {
    let new = |id: u32| numbers.after(id).unwrap_or(id);
    if connects.iter().all(|c| new(c.from_sheet) == c.from_sheet && new(c.to_sheet) == c.to_sheet) {
        return connects.clone();
    }
    Connects::from_vec(connects.iter().map(|c| Connect { from_sheet: new(c.from_sheet), to_sheet: new(c.to_sheet), ..c.clone() }).collect())
}

/// A name that says the shape's number, `Sheet.<id>`, says the new one.
fn follow_name(name: &mut Option<Arc<str>>, old: u32, new: u32) {
    if name.as_deref().and_then(|held| held.strip_prefix("Sheet.")).is_some_and(|digits| digits.parse() == Ok(old)) {
        *name = Some(Arc::from(format!("Sheet.{new}")));
    }
}
