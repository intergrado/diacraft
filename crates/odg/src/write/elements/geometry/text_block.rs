//! The block of a shape's text as the `draw:text-areas` of its outline.

use diacraft_doc::{Shape, Sheet};

use super::{num, view};
use crate::read::styling::words::is_over_the_frame;
use crate::write::elements::picture_words;

/// The cells that give a text's block a size and a place of its own, each of which the reader makes of a rectangle, whatever the shape holds.
pub(crate) const BLOCK_CELLS: [&str; 4] = ["TxtWidth", "TxtHeight", "TxtPinX", "TxtPinY"];

/// The first `draw:text-areas` rectangle of a new shape whose text has a block of its own: one of a size or a place
/// that is not the frame's, under words that are seen, or a turned one that says any of the four cells. A block that the styles of a shape from the file say has none. Its
/// coordinates describe the block *before* the text turn, so they may lie beyond the view box: a name below its symbol, a title along a strip. The shape's mirrors also mirror its text area, so
/// these coordinates stay in the shape's axes. The original cells and formulas travel beside this rectangle.
pub(crate) fn block_text_area(shape: &Shape) -> Option<String> {
    let sheet: &Sheet = &shape.sheet;
    let says = shape.holds_odf();
    if says && is_over_the_frame(sheet) {
        return None;
    }
    if is_turned(sheet) {
        return BLOCK_CELLS.iter().any(|name| sheet.cell(name).is_some()).then(|| text_area(sheet)).flatten();
    }
    // A shape that shows no words has nothing to place, and does not hold what its master says of their block.
    picture_words::holds_words(shape).then(|| face_text_area_of(sheet, says)).flatten()
}

/// Whether the text of the sheet has a turn of its own.
pub(crate) fn is_turned(sheet: &Sheet) -> bool {
    sheet.cell("TxtAngle").and_then(|cell| cell.value.as_ref()?.number()).is_some_and(|angle| angle != 0.0)
}

/// **The text block of a group's face as its `draw:text-areas`**: [`text_area`]'s rectangle, for a block of a size and a place of its own, and none for one
/// that is the whole frame (the block of a sheet that holds none of the four cells, or whose cells give the frame), which a custom shape has with no attribute. A face holds no DiaCraft data of
/// its block: the group's entry and its master carry the cells, and the attribute is how another program sets the words where DiaCraft does.
pub(crate) fn face_text_area(sheet: &Sheet) -> Option<String> {
    face_text_area_of(sheet, true)
}

/// [`face_text_area`] of a sheet whose own markup says its text's block when `says`; a new shape's styles say nothing of it.
fn face_text_area_of(sheet: &Sheet, says: bool) -> Option<String> {
    if says && is_over_the_frame(sheet) {
        return None;
    }
    let length = |name: &str| sheet.cell(name)?.value.as_ref()?.number().filter(|v| v.is_finite());
    let (w, h) = (length("Width")?, length("Height")?);
    // A local pin that is not the middle of the block moves it, whatever its pin is.
    let half = |name: &str, side: f64| length(name).unwrap_or(side) * 0.5;
    let whole = [
        ("TxtWidth", w),
        ("TxtHeight", h),
        ("TxtPinX", w * 0.5),
        ("TxtPinY", h * 0.5),
        ("TxtLocPinX", half("TxtWidth", w)),
        ("TxtLocPinY", half("TxtHeight", h)),
    ];
    if whole.iter().all(|(name, at)| length(name).is_none_or(|v| (v - at).abs() <= 1e-9)) {
        return None;
    }
    text_area(sheet)
}

/// The rectangle of a sheet's text block in its view box (`0 0 21600 21600`), as `draw:text-areas` holds it: the block's size and pin, each the frame's where no cell says it.
/// `None` for a block whose cells are not numbers, whose size is not above 0, or that falls outside what view coordinates hold; and for a turned one whose local pin is not at its middle, since
/// ODF turns the rectangle about its centre.
fn text_area(sheet: &Sheet) -> Option<String> {
    let length = |name: &str| sheet.cell(name)?.value.as_ref()?.number().filter(|v| v.is_finite());
    let or = |name: &str, absent: f64| if sheet.cell(name).is_some() { length(name) } else { Some(absent) };
    let (w, h) = (length("Width")?, length("Height")?);
    let (tw, th) = (or("TxtWidth", w)?, or("TxtHeight", h)?);
    let (cx, cy) = (or("TxtPinX", w * 0.5)?, or("TxtPinY", h * 0.5)?);
    if w <= 0.0 || h <= 0.0 || tw <= 0.0 || th <= 0.0 {
        return None;
    }
    // Cached lengths may be rounded to nine decimal places: a local pin that near the middle is the middle.
    let local = |name: &str, middle: f64| or(name, middle).map(|at| if (at - middle).abs() <= 1e-9 { middle } else { at });
    let (lx, ly) = (local("TxtLocPinX", tw * 0.5)?, local("TxtLocPinY", th * 0.5)?);
    if is_turned(sheet) && (lx != tw * 0.5 || ly != th * 0.5) {
        return None;
    }
    // Leave a block outside the view-coordinate budget in its original cells, as for an unrepresentable glue point.
    let (left, top) = view(((cx - lx) / w, (cy + (th - ly)) / h)).ok()?;
    let (right, bottom) = view(((cx + (tw - lx)) / w, (cy - ly) / h)).ok()?;
    if right - left < 1e-6 || bottom - top < 1e-6 {
        return None;
    }
    Some(format!("{} {} {} {}", num(left), num(top), num(right), num(bottom)))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/geometry/text_block/tests.rs"]
mod tests;
