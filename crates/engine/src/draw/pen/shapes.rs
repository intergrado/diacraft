//! The tools that read the two ends of a drag: Rectangle, Ellipse, Line and Arc, and what Shift does: a square, a circle, and a line or a stroke of the Pencil at a step.

use std::f64::consts::FRAC_1_SQRT_2;

use diacraft_geom::circular_arc;
use diacraft_geom::rules::MAX_ELLIPTICAL_RATIO;
use kurbo::{Point, Rect, Size};

use super::{Drawn, LEAST_SIDE, P, Tool, bounds};
use crate::draw::Problem;
use crate::draw::shapeops::CRow;

/// The step Shift holds a line or a stroke of the Pencil to, in degrees.
const STEP_DEGREES: f64 = 45.0;

/// The corner a Shift-drag from `start` to `now` makes a square (or a circle's box) with: the side is the longer of the two the pointer went, and the corner is on the side of the
/// start the pointer is on, a pointer level with the start counting as the right and above.
pub fn square_corner(start: P, now: P) -> P {
    let (dx, dy) = (now.0 - start.0, now.1 - start.1);
    let side = dx.abs().max(dy.abs());
    (start.0 + if dx < 0.0 { -side } else { side }, start.1 + if dy < 0.0 { -side } else { side })
}

/// Where a Shift-drag from `start` to `now` ends when it is held to a step of `step` degrees: the pointer's direction turned to the nearest step, and the length the pointer went
/// along it. The start itself for a pointer on the start; `now` itself for a step that is not a number above 0.
pub fn step_end(start: P, now: P, step: f64) -> P {
    if !(step.is_finite() && step > 0.0) {
        return now;
    }
    let (dx, dy) = (now.0 - start.0, now.1 - start.1);
    let length = dx.hypot(dy);
    if length == 0.0 || !length.is_finite() {
        return start;
    }
    let step = step.to_radians();
    let angle = dy.atan2(dx);
    let held = (angle / step).round() * step;
    // The length the pointer went along the direction held to: never more than the length it went.
    let along = length * (angle - held).cos();
    (start.0 + along * held.cos(), start.1 + along * held.sin())
}

/// The row of a circular arc from `from` to `to` that bows `bow`, as the Pencil writes it: an `EllipticalArcTo` whose control point is the middle of the arc and whose
/// axes are equal and not turned, so the curve is the same circle. A bow too small to leave the chord is a straight segment.
pub(super) fn arc_row(from: Point, to: Point, bow: f64) -> CRow {
    circular_arc(from, to, bow, Size::ZERO).map_or(CRow::Line(to), |arc| CRow::EllipticalArc { to, mid: arc.middle, angle: 0.0, ratio: 1.0 })
}

/// The Arc tool's row from `from` to `to`: an `EllipticalArcTo` for the quarter of the ellipse whose half-axes are the two sides of the drag, level on the page and
/// bowed to the left of the way the pointer went. Its control point is the point half-way round, `C` is 0 on the page and `D` is the side along x over the side along y, so equal
/// sides make a quarter of a circle. A side under a thousandth of the other, as of a level or an upright drag, is no axis: the arc then has no height, its control point the middle
/// of the chord and `D` 1.
fn quarter_row(from: Point, to: Point) -> CRow {
    let side = to - from;
    let (across, up) = (side.x.abs(), side.y.abs());
    let ratio = across / up;
    if !(1.0 / MAX_ELLIPTICAL_RATIO..=MAX_ELLIPTICAL_RATIO).contains(&ratio) {
        return CRow::EllipticalArc { to, mid: from.midpoint(to), angle: 0.0, ratio: 1.0 };
    }
    // The centre is the corner of the drag's box to the right of the way the pointer went, and the two half-axes run from it to the ends.
    let centre = if side.x * side.y > 0.0 { Point::new(to.x, from.y) } else { Point::new(from.x, to.y) };
    let mid = centre + ((from - centre) + (to - centre)) * FRAC_1_SQRT_2;
    // Sides that differ by the noise of their numbers make a circle, exactly.
    let ratio = if (across - up).abs() <= 1.0e-9 * up { 1.0 } else { ratio };
    CRow::EllipticalArc { to, mid, angle: 0.0, ratio }
}

/// The path of the tools that read the two ends of a drag, `first` where the button went down and `last` where it came up.
pub(super) fn by_drag(tool: Tool, first: P, last: P, shift: bool) -> Result<Drawn, Problem> {
    match tool {
        Tool::Rectangle | Tool::Ellipse => {
            let last = if shift { square_corner(first, last) } else { last };
            let (x0, x1) = (first.0.min(last.0), first.0.max(last.0));
            let (y0, y1) = (first.1.min(last.1), first.1.max(last.1));
            if x1 - x0 < LEAST_SIDE || y1 - y0 < LEAST_SIDE {
                return Err(Problem::bad(if tool == Tool::Rectangle {
                    format!("drag out a rectangle of at least {LEAST_SIDE} inch on each side")
                } else {
                    format!("drag out an ellipse of at least {LEAST_SIDE} inch on each side")
                }));
            }
            let rect = Rect::new(x0, y0, x1, y1);
            let rows = if tool == Tool::Rectangle {
                let corner = |x: f64, y: f64| Point::new(x, y);
                vec![
                    CRow::Move(corner(x0, y0)),
                    CRow::Line(corner(x1, y0)),
                    CRow::Line(corner(x1, y1)),
                    CRow::Line(corner(x0, y1)),
                    CRow::Line(corner(x0, y0)),
                ]
            } else {
                let centre = Point::new((x0 + x1) / 2.0, (y0 + y1) / 2.0);
                vec![CRow::Ellipse { centre, first: Point::new(x1, centre.y), second: Point::new(centre.x, y1) }]
            };
            Ok(Drawn { rows, closed: true, rect })
        }
        Tool::Line | Tool::Arc => {
            let last = if shift && tool == Tool::Line { step_end(first, last, STEP_DEGREES) } else { last };
            let length = (last.0 - first.0).hypot(last.1 - first.1);
            if length < LEAST_SIDE {
                return Err(Problem::bad(if tool == Tool::Line {
                    format!("drag out a line of at least {LEAST_SIDE} inch")
                } else {
                    format!("drag out an arc of at least {LEAST_SIDE} inch")
                }));
            }
            let (from, to) = (Point::new(first.0, first.1), Point::new(last.0, last.1));
            let rows = vec![CRow::Move(from), if tool == Tool::Line { CRow::Line(to) } else { quarter_row(from, to) }];
            let rect = bounds::bounds(&rows).ok_or_else(|| Problem::failed("the segment has no extent"))?;
            Ok(Drawn { rows, closed: false, rect })
        }
        Tool::Freeform | Tool::Pencil => Err(Problem::failed("a stroke tool is not read by its two ends")),
    }
}

/// The points a stroke tool reads: the stroke as it is, or with Shift the straight segment from where it began, held to a step of 45 degrees, to where it ended.
pub(super) fn straightened(points: &[P], shift: bool) -> Result<Vec<P>, Problem> {
    let (Some(first), Some(last)) = (points.first().copied(), points.last().copied()) else {
        return Err(Problem::bad("a stroke needs at least two points"));
    };
    if shift {
        let end = step_end(first, last, STEP_DEGREES);
        return Ok(vec![first, end]);
    }
    Ok(points.to_vec())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/pen/shapes/tests.rs"]
mod tests;
