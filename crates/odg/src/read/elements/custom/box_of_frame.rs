//! **A view box of no size**: for a shape that came from DrawingML, a width or a height of 0 says that one unit of its outline is a hundredth of a millimetre of its frame. For
//! any other shape it is no box. In a drawing with a scale the frame is the one **on paper**, which the lengths that are read are not.

use crate::paper::on_own_paper;
use crate::read::elements::geometry::{BoxFault, ViewBox, box_numbers, view_box};

/// Hundredths of a millimetre in an inch.
pub(super) const PER_INCH: f64 = 2540.0;

/// How the type of a shape that came from DrawingML begins.
const DRAWINGML: &str = "ooxml-";

/// What `drawooo:sub-view-size` states for the view box `text` of a shape whose `draw:type` is `ty`: the width and the height of the path's box, each when the attribute states it. `None` where the attribute is absent from a box of no size, unreadable, or gives different pairs.
fn sub_view_size(text: &str, ty: Option<&str>, sub_view: Option<&str>) -> Option<(Option<f64>, Option<f64>)> {
    let (width, height) = sides_of_the_places(text, ty);
    if !(width || height) {
        return None;
    }
    let tokens: Vec<&str> = sub_view?.split(' ').collect();
    let mut values = Vec::with_capacity(tokens.len());
    for token in tokens {
        if token.is_empty() || !token.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let value: f64 = token.parse().ok()?;
        if !value.is_finite() || value <= 0.0 {
            return None;
        }
        values.push(value);
    }
    let mut pairs = values.chunks(2).map(|pair| (pair.first().copied(), pair.get(1).copied()));
    let first = pairs.next()?;
    pairs.all(|pair| pair == first).then_some(first)
}

/// Which sides of the view box `text` of a shape whose `draw:type` is `ty` are the frame's for the path, in hundredths of a millimetre: a side of 0 that `drawooo:sub-view-size` does not give a size of its own.
pub(crate) fn sides_of_the_frame(text: &str, ty: Option<&str>, sub_view: Option<&str>) -> (bool, bool) {
    let (width, height) = sides_of_the_places(text, ty);
    let sub = sub_view_size(text, ty, sub_view);
    (width && sub.is_none_or(|(w, _)| w.is_none()), height && sub.is_none_or(|(_, h)| h.is_none()))
}

/// Which sides of the view box `text` of a shape whose `draw:type` is `ty` are the frame's for its text areas, glue points and handles, in hundredths of a millimetre: the sides of 0.
fn sides_of_the_places(text: &str, ty: Option<&str>) -> (bool, bool) {
    match box_numbers(text).filter(|_| ty.is_some_and(|ty| ty.starts_with(DRAWINGML))) {
        Some([_, _, width, height]) if width >= 0.0 && height >= 0.0 => (width == 0.0, height == 0.0),
        _ => (false, false),
    }
}

/// Whether the view box `text` of a shape whose `draw:type` is `ty` counts in hundredths of a millimetre of the frame.
pub(crate) fn has_box_of_the_frame(text: &str, ty: Option<&str>) -> bool {
    let (width, height) = sides_of_the_places(text, ty);
    width || height
}

/// The view box `text` of a shape whose `draw:type` is `ty` and whose frame is `w` by `h` inches of the drawing: as [`view_box`] reads it, with the frame's size on paper for a side of 0 where that is
/// what it means.
pub(crate) fn box_of_shape(text: &str, ty: Option<&str>, (w, h): (f64, f64)) -> Option<Result<ViewBox, BoxFault>> {
    if !has_box_of_the_frame(text, ty) {
        return view_box(text);
    }
    let [left, top, width, height] = box_numbers(text)?;
    // (A frame of no size draws no point apart from another, whatever the unit is.)
    let side = |stated: f64, inches: f64| {
        if stated > 0.0 { stated } else { Some(on_own_paper(inches) * PER_INCH).filter(|s| s.is_finite() && *s > 0.0).unwrap_or(1.0) }
    };
    Some(Ok(ViewBox { left, top, width: side(width, w), height: side(height, h) }))
}

/// The view box of the path of a shape whose view box `text` is one of no size: [`box_of_shape`] with each side of 0 that `drawooo:sub-view-size` states given that size.
pub(crate) fn box_of_path(text: &str, ty: Option<&str>, frame: (f64, f64), sub_view: Option<&str>) -> Option<Result<ViewBox, BoxFault>> {
    let made = box_of_shape(text, ty, frame)?;
    let mut vb = match made {
        Ok(vb) => vb,
        Err(fault) => return Some(Err(fault)),
    };
    let Some((sub_width, sub_height)) = sub_view_size(text, ty, sub_view) else { return Some(Ok(vb)) };
    let Some([_, _, width, height]) = box_numbers(text) else { return Some(Ok(vb)) };
    if width == 0.0
        && let Some(sub) = sub_width
    {
        vb.width = sub;
    }
    if height == 0.0
        && let Some(sub) = sub_height
    {
        vb.height = sub;
    }
    Some(Ok(vb))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/elements/custom/box_of_frame/tests.rs"]
mod tests;
