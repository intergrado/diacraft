//! Where an end lies on an outline, in the shape's own box (S-R63 point 3): on the line from the aim to the middle, or in line, on the level
//! or upright line through the aim.

use super::callout::callout_end;
use super::ellipse::ellipse;
use super::nearest::nearest;
use super::polygon_point::outline_point;
use super::rectangle::rectangle;
use super::rhombus::rhombus;
use super::triangle::triangle;
use super::{Outline, backbone};
use crate::read::geom::{Pt, Rect};

/// How far off a level or upright line an end may be and still be on it, in px.
const ON_LINE: f64 = 1.0e-6;

/// The end on `outline`, of a box of `w` by `h` px at the origin, for the aim `aim`: `in_line` on the level or upright line through the aim, else on the line to the middle. The
/// middle where no line meets the outline, and for a box of no width and no height.
pub(in crate::model) fn meet(outline: &Outline, w: f64, h: f64, aim: Pt, in_line: bool) -> Pt {
    let centre = Pt { x: w * 0.5, y: h * 0.5 };
    // The end on a stem is its point nearest to the aim, and its first point for an aim that is nowhere.
    if let Outline::Stem { from, to } = *outline {
        return nearest(from, to, aim);
    }
    if !(aim.x.is_finite() && aim.y.is_finite()) || (w <= 0.0 && h <= 0.0) {
        return centre;
    }
    let end = match outline {
        Outline::Rect => Some(rectangle(w, h, aim, in_line)),
        Outline::Bar => Some(rectangle(w, h, aim, true)),
        Outline::Middle => None,
        Outline::Part { x, y, w: wide, h: high, tail } => Some(callout_end((w, h), (*x, *y, *wide, *high), tail, aim, in_line)),
        Outline::Stem { .. } => None,
        Outline::Ellipse { rx, ry } => Some(ellipse(*rx, *ry, w, h, aim, in_line)),
        Outline::Rhombus => rhombus(w, h, aim, in_line),
        Outline::Triangle(direction) => Some(triangle(w, h, *direction, aim, in_line)),
        Outline::Backbone { upright, off } => Some(backbone::end(w, h, (*upright, *off), aim)),
        Outline::Cloud(points) => {
            let range = bounds(points);
            outline_point(points, centre, range, aim, in_line).or_else(|| Some(ellipse(w * 0.5, h * 0.5, w, h, aim, in_line)))
        }
        Outline::Poly(points) => outline_point(points, centre, Rect { x: 0.0, y: 0.0, width: w, height: h }, aim, in_line),
    };
    end.filter(|p| p.x.is_finite() && p.y.is_finite()).unwrap_or(centre)
}

/// The box round the points.
fn bounds(points: &[Pt]) -> Rect {
    let low = points.iter().fold(Pt { x: f64::MAX, y: f64::MAX }, |a, p| Pt { x: a.x.min(p.x), y: a.y.min(p.y) });
    let high = points.iter().fold(Pt { x: f64::MIN, y: f64::MIN }, |a, p| Pt { x: a.x.max(p.x), y: a.y.max(p.y) });
    Rect { x: low.x, y: low.y, width: high.x - low.x, height: high.y - low.y }
}

/// Where the line from the aim `toward` to the middle of a box of `w` by `h` px crosses `outline`: the box's own frame again.
pub(in crate::model) fn crossing(outline: &Outline, w: f64, h: f64, toward: Pt) -> Pt {
    meet(outline, w, h, toward, false)
}

/// Where the level line `y = at` (or, not `level`, the upright line `x = at`) crosses `outline` in a box of `w` by `h` px: the coordinate along the line of the crossing on the
/// low side (left or top) when `low`, else on the high side. `None` when the line misses the outline.
pub(in crate::model) fn on_line(outline: &Outline, w: f64, h: f64, level: bool, at: f64, low: bool) -> Option<f64> {
    if matches!(outline, Outline::Stem { .. } | Outline::Middle) {
        return None;
    }
    // An aim past the box on that side and level with the line: the end in line is where the line crosses.
    let reach = w + h + 1.0;
    let aim = match (level, low) {
        (true, true) => Pt { x: -reach, y: at },
        (true, false) => Pt { x: w + reach, y: at },
        (false, true) => Pt { x: at, y: -reach },
        (false, false) => Pt { x: at, y: h + reach },
    };
    let end = meet(outline, w, h, aim, true);
    let (on, along) = if level { (end.y, end.x) } else { (end.x, end.y) };
    ((on - at).abs() < ON_LINE).then_some(along)
}
