//! `draw:image-opacity`: the `Transparency` of a picture, which the frame's own graphic style says.

use diacraft_doc::{Cell, FormulaSlot, Sheet};

use super::{CellVal, Op, Val, op};
use crate::read::values::names::Ns;

/// How many whole percent of a picture of this `Transparency` can be seen, a half rounded up: what the attribute says and a read takes.
fn percent_of(transparency: f64) -> f64 {
    ((1.0 - transparency) * 100.0 + 0.5).floor()
}

/// The operation for a picture's `Transparency`: the whole percent that can be seen, and no attribute for a cell that is gone or leaves all of it seen. `Err` for a value that is no share.
pub(crate) fn of_transparency(value: Option<&CellVal>) -> Result<Op, &'static str> {
    let Some(value) = value else { return Ok(op(Ns::Draw, "image-opacity", Val::Remove)) };
    let share = value.number.filter(|n| n.is_finite() && (0.0..=1.0).contains(n)).ok_or("a transparency that is not a number from 0 to 1")?;
    let percent = percent_of(share);
    let said = if percent >= 100.0 { Val::Remove } else { Val::Text(format!("{percent}%")) };
    Ok(op(Ns::Draw, "image-opacity", said))
}

/// What the style of a picture with `sheet` is told of its `Transparency`, and whether a read of that gives the cell back, so that DiaCraft's data need not carry it: a formula, a share that is no whole percent
/// and a 0, for which no attribute is written, the attribute cannot hold.
pub(crate) fn said_of(sheet: &Sheet) -> (Option<CellVal>, bool) {
    let Some(cell) = sheet.cell("Transparency") else { return (None, true) };
    let Some(value) = cell.value.as_ref() else { return (None, false) };
    let said = CellVal::showing(cell, value);
    let is_whole = said
        .number
        .is_some_and(|share| (0.0..=1.0).contains(&share) && percent_of(share) < 100.0 && (1.0 - percent_of(share) / 100.0 - share).abs() < 1e-9);
    (Some(said), is_whole && is_plain(cell))
}

/// Whether the cell holds nothing beside its value.
fn is_plain(cell: &Cell) -> bool {
    cell.formula == FormulaSlot::Absent && cell.extra.is_none() && !cell.carries_attributes()
}
