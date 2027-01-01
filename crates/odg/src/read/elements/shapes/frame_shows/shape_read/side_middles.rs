//! The four connection points that a shape with two ends has at the middles of its sides, at the size that DiaCraft's data gives it.

use std::sync::Arc;

use diacraft_doc::Sheet;

use super::super::number_of;
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::cost;
use crate::read::values::cells;

/// How far a value may be from the share of the side it stands for, in inches, before it is worked out again.
const SAME: f64 = 1e-9;

/// Works the places of the points out again that are shares of `Width` and of `Height` (`Width*0.5`). The markup says the size between the two ends, and DiaCraft's data another `Width` or `Height`, which
/// was typed: the formulas of the points are the same at both, and their values are not.
pub(super) fn follow_the_size(r: &mut Reader, sheet: &mut Sheet) -> Result<(), OdgError> {
    let sides = [("X", "Width", number_of(sheet, "Width")), ("Y", "Height", number_of(sheet, "Height"))];
    let Some(section) = sheet.sections.iter_mut().find(|section| section.name.as_str() == "Connection" && section.ix.is_none()) else {
        return Ok(());
    };
    r.take_items(section.rows.len())?;
    let place = |row: &diacraft_doc::Row, (cell, side, size): (&str, &str, Option<f64>)| {
        let held = row.cells.get(cell)?;
        let value = share_of(held.formula.text()?, side)? * size?;
        (held.value.as_ref().and_then(diacraft_doc::Value::number).is_none_or(|was| (was - value).abs() > SAME)).then_some(value)
    };
    if !section.rows.iter().any(|row| sides.iter().any(|side| place(row, *side).is_some())) {
        return Ok(());
    }
    // The section is one that shapes of a size share: this shape has one of its own from here on.
    r.take_items(cost::SECTION.saturating_add(section.rows.len().saturating_mul(cost::ROW)))?;
    for row in Arc::make_mut(section).rows.iter_mut() {
        for side in sides {
            let Some(value) = place(row, side) else { continue };
            if let Some(cell) = Arc::make_mut(row).cells.get_mut(side.0) {
                cell.value = Some(cells::number(value));
            }
        }
    }
    Ok(())
}

/// The share of `side` that `formula` says, as the reader writes one: the side itself, or the side times a number.
fn share_of(formula: &str, side: &str) -> Option<f64> {
    match formula.strip_prefix(side)? {
        "" => Some(1.0),
        times => times.strip_prefix('*')?.parse().ok().filter(|share: &f64| share.is_finite()),
    }
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/odg/src/read/elements/shapes/frame_shows/shape_read/side_middles/tests.rs"]
mod tests;
