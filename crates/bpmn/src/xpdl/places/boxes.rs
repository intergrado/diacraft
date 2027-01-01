//! Measures of boxes and points, in units of the file with y down.

use crate::model::Point;
use crate::raw::Bounds;

/// `pair` as along and across a pool, or back from it: x runs along a pool whose lanes lie one under the next, and y along an upright one.
pub(super) fn turn(pair: (f64, f64), is_vertical: bool) -> (f64, f64) {
    if is_vertical { (pair.1, pair.0) } else { pair }
}

/// The box whose corner and size are `corner` and `size`, each along and across a pool.
pub(super) fn laid(corner: (f64, f64), size: (f64, f64), is_vertical: bool) -> Bounds {
    let ((x, y), (width, height)) = (turn(corner, is_vertical), turn(size, is_vertical));
    Bounds { x, y, width, height }
}

/// `point`, moved by `by`.
pub(super) fn plus(point: Point, by: Point) -> Point {
    (point.0 + by.0, point.1 + by.1)
}

pub(super) fn middle(bounds: &Bounds) -> Point {
    (bounds.x + bounds.width / 2.0, bounds.y + bounds.height / 2.0)
}

/// Whether `point` is in `bounds` or on its border.
pub(super) fn holds(bounds: &Bounds, point: Point) -> bool {
    distance(bounds, point) <= 0.0
}

/// Whether `point` is in `bounds` and not on its border.
pub(super) fn is_inside(bounds: &Bounds, (x, y): Point) -> bool {
    x > bounds.x && x < bounds.x + bounds.width && y > bounds.y && y < bounds.y + bounds.height
}

/// Whether `inner` lies in `outer`, `spare` past each side allowed.
pub(super) fn is_within(inner: &Bounds, outer: &Bounds, spare: f64) -> bool {
    inner.x >= outer.x - spare
        && inner.y >= outer.y - spare
        && inner.x + inner.width <= outer.x + outer.width + spare
        && inner.y + inner.height <= outer.y + outer.height + spare
}

/// Whether the two boxes share more than a border.
pub(super) fn overlap(one: &Bounds, other: &Bounds) -> bool {
    one.x < other.x + other.width && other.x < one.x + one.width && one.y < other.y + other.height && other.y < one.y + one.height
}

/// How far `point` is from `bounds`: 0 in it and on its border.
pub(super) fn distance(bounds: &Bounds, (x, y): Point) -> f64 {
    let past = |at: f64, least: f64, length: f64| (least - at).max(at - (least + length)).max(0.0);
    past(x, bounds.x, bounds.width).hypot(past(y, bounds.y, bounds.height))
}

/// Where the leg from `inside`, a point inside `bounds`, to `outside`, one that is not, crosses the border.
pub(super) fn crossing(bounds: &Bounds, inside: Point, outside: Point) -> Point {
    // How much of the leg lies before the side it runs to.
    let share = |from: f64, to: f64, least: f64, length: f64| {
        let side = if to > from { least + length } else { least };
        if to == from { f64::INFINITY } else { (side - from) / (to - from) }
    };
    let across = share(inside.0, outside.0, bounds.x, bounds.width);
    let down = share(inside.1, outside.1, bounds.y, bounds.height);
    let least = across.min(down).min(1.0);
    (inside.0 + (outside.0 - inside.0) * least, inside.1 + (outside.1 - inside.1) * least)
}
