//! The connection points of a one-dimensional shape as places in the box its element takes up on the page.
//!
//! LibreOffice measures the `draw:glue-point` elements of a `draw:line` in the box of its two ends, and those of a polyline or a path in the box of its outline, in the page's axes. The frame of
//! such a shape is none of these: it lies along the ends, may have a height and may hold its pin anywhere, so each point is taken to the page first.

use diacraft_doc::{Row, Sheet};

use super::{GlueFrame, GluePoint, GlueRow, MOST_GLUE_POINTS, number, share_of};
use crate::ext::connects::glue_way::way_out;
use crate::read::{Affine, Boxed, Place};
use crate::write::elements::deletions::rows_left;
use crate::write::elements::own::{self, NO_TURN};
use crate::write::splice::shapes::poly;

/// How far past the box of its element a point may lie and still be on it, inches: a file holds the corners of an outline in hundredths of a millimetre (3.9E-4 of an inch).
const ON_THE_BOX: f64 = 5.0e-4;

/// The element a one-dimensional shape is written as, by the box its points are measured in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LineBox {
    /// A `draw:line`: the box of its two ends.
    Ends,
    /// A `draw:polyline` or a `draw:path`: the box of the outline it draws.
    Outline,
}

/// The connection points that lie in the box of the element, as shares of it, each with the number of its row, and the frame they are written in: the box itself, upright on the page.
///
/// **A point past the box is left out**: an element can name no place there (the corner of a wall that is written as the line between its ends). So is one whose place is no number. `None` when the
/// section has more rows than an element may have points, when the numbers of its rows do not rise, and for a shape with no box: no end is a number, or its outline is none the writer says. `outer` is
/// the map of the groups around the shape; each row looked at is a step of `steps`.
pub(crate) fn line_rows_of(sheet: &Sheet, outer: &Affine, of: LineBox, steps: &mut u64) -> Option<(Vec<GlueRow>, GlueFrame)> {
    let map = own::compose(outer, &own::local_to_parent(sheet)?);
    let [left, bottom, right, top] = match of {
        LineBox::Ends => {
            let [a, b] = own::ends(sheet, outer)?;
            [a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)]
        }
        LineBox::Outline => poly::extent(&poly::segs_of(sheet, outer, steps)?)?,
    };
    let size = (right - left, top - bottom);
    if !(size.0.is_finite() && size.1.is_finite()) {
        return None;
    }
    let frame = GlueFrame { place: Place { angle: 0.0, flip: (false, false), boxed: Boxed::Line }, size };
    let Some(section) = sheet.sections.iter().find(|s| s.name.as_str() == "Connection" && !s.del) else { return Some((Vec::new(), frame)) };
    let section = rows_left(section);
    if section.rows.len() > MOST_GLUE_POINTS {
        return None;
    }
    *steps = steps.saturating_add(section.rows.len() as u64);
    let own_size = (own::cell_number(sheet, "Width").unwrap_or(0.0), own::cell_number(sheet, "Height").unwrap_or(0.0));
    let (mut out, mut last): (Vec<GlueRow>, Option<usize>) = (Vec::with_capacity(section.rows.len()), None);
    for row in &section.rows {
        let ix = usize::try_from(row.ix?).ok()?;
        if last.replace(ix).is_some_and(|before| before >= ix) {
            return None;
        }
        let Some(at) = place_of(row, sheet) else { continue };
        let (x, y) = map.apply(at.0, at.1);
        let (Some(x), Some(y)) = (share_in(x, (left, right)), share_in(y, (bottom, top))) else { continue };
        out.push(GlueRow { row: ix, point: GluePoint { x, y, way: way_on_page(row, (at, own_size), &map) } });
    }
    Some((out, frame))
}

/// The place of a row in the shape's own frame, inches: the share its formula says of the side (`Width*0.5`), or its value.
fn place_of(row: &Row, sheet: &Sheet) -> Option<(f64, f64)> {
    let at = |name: &str, side: &str| {
        let share = share_of(row.cells.get(name), side).zip(own::cell_number(sheet, side)).map(|(share, side)| share * side);
        share.or_else(|| number(row, name)).filter(|v| v.is_finite())
    };
    Some((at("X", "Width")?, at("Y", "Height")?))
}

/// The share of the side from `from` to `to` that `at` is at, held to the side: `None` past it by more than [`ON_THE_BOX`]. A box with no length along an axis has its points at the middle of it.
fn share_in(at: f64, (from, to): (f64, f64)) -> Option<f64> {
    let length = to - from;
    if !(at >= from - ON_THE_BOX && at <= to + ON_THE_BOX) {
        return None;
    }
    let share = (at - from) / length;
    Some(if length > 0.0 && share.is_finite() { share.clamp(0.0, 1.0) } else { 0.5 })
}

/// The way out of a row, which is at `at` in the shape's own frame of `size`, as a direction of the page: `None` for none. What a turn held at nine places leaves of an axis is none of it.
fn way_on_page(row: &Row, (at, size): ((f64, f64), (f64, f64)), map: &Affine) -> Option<(f64, f64)> {
    let (x, y) = way_out(at, size, (number(row, "DirX").unwrap_or(0.0), number(row, "DirY").unwrap_or(0.0)));
    let (origin, tip) = (map.apply(0.0, 0.0), map.apply(x, y));
    let length = x.hypot(y);
    let along = |v: f64| if v.abs() <= NO_TURN * length { 0.0 } else { v };
    let way = (along(tip.0 - origin.0), along(tip.1 - origin.1));
    (way != (0.0, 0.0)).then_some(way)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/geometry/line_rows/tests.rs"]
mod tests;
