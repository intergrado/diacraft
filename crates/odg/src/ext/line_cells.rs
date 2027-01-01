//! **The frame that the reader gives a line or a connector from its two ends**, cell by cell.

use diacraft_doc::Sheet;

use super::native::{constant_near, formula_is, to_nine_places};
use crate::write::elements::own::frame_number;

/// The cells of the frame that the reader works out from the two ends.
pub(crate) const FROM_THE_ENDS: [&str; 7] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle"];

/// Whether the reader gives the cell `name` of the line whose own sheet is `sheet` as the sheet has it. The formula says so, and the height is the constant 0. **The local pin is the reader's only
/// with the value the reader gives it too**, half the way between the ends and 0: a line whose own `Width` or `Height` is another (a figure with a frame of its own, a width that was typed over)
/// holds another value under the same formula.
pub(crate) fn is_from_the_ends(sheet: &Sheet, name: &str) -> bool {
    let cell = sheet.cells.get(name);
    let holds = |want: f64| cell.and_then(|c| c.value.as_ref()?.number()).is_some_and(|held| to_nine_places(held, want));
    match name {
        "PinX" => formula_is(cell, "(BeginX+EndX)/2"),
        "PinY" => formula_is(cell, "(BeginY+EndY)/2"),
        "Width" => formula_is(cell, "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
        "Height" => constant_near(cell, 0.0),
        "Angle" => formula_is(cell, "ATAN2(EndY-BeginY,EndX-BeginX)"),
        "LocPinX" => formula_is(cell, "Width*0.5") && between_the_ends(sheet).is_none_or(|length| holds(length * 0.5)),
        "LocPinY" => formula_is(cell, "Height*0.5") && holds(0.0),
        _ => false,
    }
}

/// The way from the one end to the other. (An end of no number is written at the 0 it counts for.)
fn between_the_ends(sheet: &Sheet) -> Option<f64> {
    let at = |name: &str| frame_number(sheet, name);
    let (bx, by, ex, ey) = (at("BeginX")?, at("BeginY")?, at("EndX")?, at("EndY")?);
    Some((ex - bx).hypot(ey - by))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/ext/line_cells/tests.rs"]
mod tests;
