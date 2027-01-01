//! The two flips of a door, a window or an opening that a wall holds, kept apart from what the items of its menu turn over.
//!
//! `FlipX` and `FlipY` read a `User` cell of the shape, which Reverse Left/Right and Reverse In/Out Opening turn over. A side of a room that turns its doors over ([`seated`]) makes each
//! flip the opposite of that cell, `NOT(User.FlipH)`, and any other makes it the cell again, so that a door that slides from side to side keeps what the person chose. A flip a command
//! makes ([`set`]) is the cell's too, whichever way it is read.

use diacraft_doc::{CellAddr, CellEdit, Document, RowKey, SheetRef, WriteOrigin, WriteOutcome};
use diacraft_units::{Quantity, Unit};

use super::formula;
use crate::draw::{Problem, Reader};

/// The two flips.
const FLIPS: [&str; 2] = ["FlipX", "FlipY"];

/// What a flip of a shape is made of.
struct Flip {
    /// Whether the cell is the opposite of what it reads.
    opposite: bool,
    /// What it reads: a formula, or the text of its number.
    reads: String,
    /// The `User` cell that is, when it is one of the shape's.
    row: Option<CellAddr>,
    /// The value of the cell.
    on: bool,
}

impl Flip {
    fn of(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> Flip {
        let addr = CellAddr::direct(name);
        let on = reader.addr_number(sheet, &addr) != 0.0;
        let text = reader.resolver().resolve(sheet, &addr).and_then(|found| found.formula.cell).and_then(|cell| cell.formula.text()).map(str::trim);
        let inner = text.and_then(|text| text.strip_prefix("NOT(")).and_then(|text| text.strip_suffix(')')).filter(|text| is_whole(text));
        let opposite = inner.is_some();
        let reads = inner.or(text).map_or_else(|| number(on != opposite).to_owned(), str::to_owned);
        let row = reads.strip_prefix("User.").filter(|row| row.chars().all(|c| c.is_alphanumeric() || c == '_'));
        let row = row.map(|row| CellAddr::in_row("User", None, RowKey::name(row), "Value")).filter(|addr| reader.is_set(sheet, addr));
        Flip { opposite, reads, row, on }
    }
}

/// Whether each bracket of `text` that closes was opened in it: the `NOT(...)` round it is one call.
fn is_whole(text: &str) -> bool {
    let mut open = 0_usize;
    text.chars().all(|c| {
        match c {
            '(' => open = open.saturating_add(1),
            ')' if open == 0 => return false,
            ')' => open -= 1,
            _ => {}
        }
        true
    })
}

/// A flag as a formula or a cell holds it.
fn number(on: bool) -> &'static str {
    if on { "1" } else { "0" }
}

/// The cells of the shape `sheet` that make its two flips what a wall wants, when they are not: with `over`, the opposite of what the shape's menu says, which with a turn of the shape by
/// half a turn is the same picture.
pub(super) fn seated(reader: &Reader<'_>, sheet: &SheetRef, over: bool) -> Vec<(SheetRef, CellAddr, CellEdit)> {
    FLIPS
        .into_iter()
        .filter_map(|name| {
            let flip = Flip::of(reader, sheet, name);
            if flip.opposite == over {
                return None;
            }
            let text = if over { format!("NOT({})", flip.reads) } else { flip.reads };
            Some((sheet.clone(), CellAddr::direct(name), formula(&text, if flip.on { 0.0 } else { 1.0 }, "BOOL")))
        })
        .collect()
}

/// Makes the flip `name` of the shape `sheet` `on`, by the `User` cell it reads when it reads one. → whether it is: a cell a `GUARD` keeps is not written.
pub(super) fn set(doc: &mut Document, sheet: &SheetRef, name: &str, on: bool) -> Result<bool, Problem> {
    let flip = Flip::of(&Reader::new(doc), sheet, name);
    if flip.on == on {
        return Ok(true);
    }
    let (addr, value) = match (flip.row, flip.opposite) {
        (Some(row), opposite) => (row, on != opposite),
        (None, false) => (CellAddr::direct(name), on),
        (None, true) => {
            let edit = formula(&format!("NOT({})", number(!on)), if on { 1.0 } else { 0.0 }, "BOOL");
            return Ok(doc.write_cell(sheet, &CellAddr::direct(name), edit, WriteOrigin::Drawing)? == WriteOutcome::Written);
        }
    };
    let made = diacraft_calc::write_value(doc, sheet, &addr, &Quantity::new(if value { 1.0 } else { 0.0 }, Unit::Unitless), WriteOrigin::Drawing)?;
    Ok(made == WriteOutcome::Written)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/floorplan/flips/tests.rs"]
mod tests;
