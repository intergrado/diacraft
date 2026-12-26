//! **A view box of no size**: for a shape that came from DrawingML, a width or a height of 0 says that one unit of its outline is a hundredth of a millimetre of its frame. For
//! any other shape it is no box.

use crate::read::elements::geometry::{BoxFault, ViewBox, box_numbers, view_box};

/// Hundredths of a millimetre in an inch.
pub(super) const PER_INCH: f64 = 2540.0;

/// How the type of a shape that came from DrawingML begins.
const DRAWINGML: &str = "ooxml-";

/// Which sides of the view box `text` of a shape whose `draw:type` is `ty` are the frame's, in hundredths of a millimetre: the width and the height.
pub(crate) fn sides_of_the_frame(text: &str, ty: Option<&str>) -> (bool, bool) {
    match box_numbers(text).filter(|_| ty.is_some_and(|ty| ty.starts_with(DRAWINGML))) {
        Some([_, _, width, height]) if width >= 0.0 && height >= 0.0 => (width == 0.0, height == 0.0),
        _ => (false, false),
    }
}

/// Whether the view box `text` of a shape whose `draw:type` is `ty` counts in hundredths of a millimetre of the frame.
pub(crate) fn has_box_of_the_frame(text: &str, ty: Option<&str>) -> bool {
    let (width, height) = sides_of_the_frame(text, ty);
    width || height
}

/// The view box `text` of a shape whose `draw:type` is `ty` and whose frame is `w` by `h` inches: as [`view_box`] reads it, with the frame's own size for a side of 0 where that is what it means.
pub(crate) fn box_of_shape(text: &str, ty: Option<&str>, (w, h): (f64, f64)) -> Option<Result<ViewBox, BoxFault>> {
    if !has_box_of_the_frame(text, ty) {
        return view_box(text);
    }
    let [left, top, width, height] = box_numbers(text)?;
    // (A frame of no size draws no point apart from another, whatever the unit is.)
    let side =
        |stated: f64, inches: f64| if stated > 0.0 { stated } else { Some(inches * PER_INCH).filter(|s| s.is_finite() && *s > 0.0).unwrap_or(1.0) };
    Some(Ok(ViewBox { left, top, width: side(width, w), height: side(height, h) }))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/elements/custom/box_of_frame/tests.rs"]
mod tests;
