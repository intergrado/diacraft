//! A part that lets go of the one that holds it: each of its cells that names the other becomes the number it showed, and its `User.JoinEnd` is 0.

use diacraft_doc::{CellAddr, CellEdit, Shape, SheetRef, Value};

use super::parts::{HELD, formula, join_end};
use super::take::CellChange;
use crate::draw::sheet_refs;
use crate::schedule::parts::user;

/// The writes that make the part `shape`, at `sheet`, let go of the shape `by`. The numbers are those of `was`, the part as the edit found it, so that it stays where it was; without one
/// those it shows now. What the edit wrote itself, and a cell that a `GUARD` protects, stays.
pub(super) fn writes(sheet: &SheetRef, shape: &Shape, was: Option<&Shape>, by: u32) -> Vec<CellChange> {
    let mut writes: Vec<CellChange> = Vec::new();
    for name in HELD {
        let Some(cell) = shape.sheet.cell(name).filter(|cell| !cell.is_guarded()) else { continue };
        if !formula(shape, name).is_some_and(|source| sheet_refs(source).iter().any(|(_, _, id)| *id == by)) {
            continue;
        }
        let shown = was.and_then(|was| was.sheet.cell(name)).and_then(|cell| cell.value.clone()).or_else(|| cell.value.clone());
        if let Some(value) = shown {
            writes.push((sheet.clone(), CellAddr::direct(name), CellEdit::Value(value)));
        }
    }
    if join_end(shape).is_some() {
        writes.push((sheet.clone(), user("JoinEnd"), CellEdit::Value(Value::from_text("0"))));
    }
    writes
}
