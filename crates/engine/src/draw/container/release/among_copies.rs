//! The ties that a copy on another page keeps: those between the shapes that are copied.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Sheet};

use crate::draw::remap::{refers_outside, with_cells};
use crate::draw::ties::{MEMBERS, TARGET, Ties};

/// The sheet of a shape that is copied to another page, the ties to the shapes that are not in `copied` taken out of its `Relationships`. There a formula that names a shape not copied is made the
/// constant of its cached value, and the ties between the shapes copied would go with it: a lane would be in no list, and a container that stood in another would hold nothing.
///
/// The shape a callout points at is left to the copy's step for callouts, which puts the end of the leader where it stands (`callouts::cut_uncopied`).
///
/// The same sheet when each shape named is copied, when no tie is left, and when the formula is no plain list of ties.
pub(crate) fn among_copies(sheet: &Arc<Sheet>, copied: &HashMap<u32, u32>) -> Arc<Sheet> {
    let same = || Arc::clone(sheet);
    let Some(cell) = sheet.cell("Relationships") else { return same() };
    if !cell.formula.text().is_some_and(|text| refers_outside(text, copied)) {
        return same();
    }
    let mut ties = Ties::of_cell(Some(cell));
    if !ties.is_rewritable() {
        return same();
    }
    let codes: BTreeSet<u32> = ties.calls.iter().map(|(code, _)| *code).filter(|code| *code != TARGET).collect();
    let mut cut = false;
    for code in codes {
        cut |= ties.retain_sheets(code, |id| copied.contains_key(&id));
    }
    if !cut {
        return same();
    }
    ties.drop_emptied(&[MEMBERS]);
    if ties.calls.is_empty() {
        return same();
    }
    let kept = Cell { formula: Cell::with_formula(&ties.print(), None).formula, ..cell.clone() };
    with_cells(sheet, vec![(CellAddr::direct("Relationships"), kept)])
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/container/release/among_copies/tests.rs"]
mod tests;
