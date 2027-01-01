//! The way out of a shape for an end that stands inside the shape's box: the side it leaves by. A connection point that faces no way and stands near a side of the box leaves by it (`docs/commands/connectors.md`,
//! "The way an end leaves"): the side points of a Semi-circle and a Semi-ellipse stand so. The route is made from the side and the glued point is put in front of it, so that the shape
//! stays one the path does not cross. An end on the outline a shape draws inside its box leaves along the leg it shares with the other end.

use diacraft_doc::ShapeRef;

use crate::draw::glue::{AT_POINT, point_way};
use crate::draw::read::{ConnectionPoint, Reader};
use crate::draw::route::{Dir, P, distance_squared, dot, sub};
use crate::draw::route_clear::{self, Quad};

/// How near a side a point stands to leave by it, as a share of the box's extent across that side.
const NEAR_SHARE: f64 = 0.25;

/// Shares, and distances, closer than this are equal.
const SAME: f64 = 1.0e-9;

/// How far past the side the place a route is made from stands.
const PAST: f64 = 1.0e-9;

/// The way out that the direction of the connection point `point` of `target` says, as a direction of the page as long as the cells make it: the one of the direction and its opposite that
/// [`point_way`] leaves by, and in the middle of the box, where that is neither, the direction itself: a glue point of an `.odg` file says its way out there too. `None` for a point with no
/// direction, whatever way a route leaves it.
pub(crate) fn own_way_out(reader: &Reader<'_>, target: &ShapeRef, point: &ConnectionPoint) -> Option<P> {
    let given = (point.dir_x, point.dir_y);
    Dir::from_vector(given.0, given.1)?;
    let against = point_way(reader, target, point, (point.x, point.y)).is_some_and(|way| dot(way.dir.vector(), given) < 0.0);
    Some(if against { (-given.0, -given.1) } else { given })
}

/// [`own_way_out`] for a point of a shape of an `.odg` file, where the file has the last word: a point that it says is left through the shape
/// ([`diacraft_odg::rows_left_through`]) is left by its direction as the cells give it.
pub(super) fn odg_way_out(reader: &Reader<'_>, target: &ShapeRef, point: &ConnectionPoint) -> Option<P> {
    let way = own_way_out(reader, target, point)?;
    let given = (point.dir_x, point.dir_y);
    let is_through = || reader.doc().shape(target).is_some_and(|shape| diacraft_odg::rows_left_through(shape).contains(&point.index));
    Some(if dot(way, given) < 0.0 && is_through() { given } else { way })
}

/// The side of the box of four corners in order round it that `at` leaves by, as the way out of that side. `None` for a point that is not strictly inside the box, or farther than a
/// quarter of the box's extent from every side. Of the sides it is that near, it is the nearest one; at one distance, the side that faces `other` more (the way out of it points more
/// toward `other`); the first of equals after that.
pub(super) fn side_of(corners: &Quad, at: P, other: P) -> Option<Dir> {
    let turn = winding(corners)?;
    let mut best: Option<(f64, f64, P)> = None;
    for i in 0..4 {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        let edge = sub(b, a);
        let length = edge.0.hypot(edge.1);
        if !(length.is_finite() && length > 0.0) {
            return None;
        }
        let out = (edge.1 * turn / length, -edge.0 * turn / length);
        // The distance in from this side, and how far in the opposite side is: the box's extent across this one.
        let (distance, extent) = (dot(out, sub(a, at)), dot(out, sub(a, corners[(i + 2) % 4])));
        if !(distance > 0.0 && extent > 0.0) {
            return None;
        }
        if distance > extent * NEAR_SHARE + SAME {
            continue;
        }
        let facing = dot(out, sub(other, at));
        let better = best.is_none_or(|(least, most, _)| distance < least - SAME || (distance <= least + SAME && facing > most + SAME));
        if better {
            best = Some((distance, facing, out));
        }
    }
    let (_, _, out) = best?;
    Dir::from_vector(out.0, out.1)
}

/// Where the line from `at`, which stands inside the box of four `corners`, along the axis way `way` leaves the box, a hair past the side: a place on the side itself would be inside the
/// box for one rounding of its numbers and outside it for another. `None` for a point that is not inside the box.
pub(crate) fn meet(corners: &Quad, at: P, way: Dir) -> Option<P> {
    let turn = winding(corners)?;
    let step = way.vector();
    let mut least = f64::INFINITY;
    for i in 0..4 {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        let edge = sub(b, a);
        let out = (edge.1 * turn, -edge.0 * turn);
        let (inward, rate) = (dot(out, sub(a, at)), dot(out, step));
        if inward.is_nan() || inward <= 0.0 {
            return None;
        }
        if rate > 0.0 {
            least = least.min(inward / rate);
        }
    }
    let met = (at.0 + step.0 * (least + PAST), at.1 + step.1 * (least + PAST));
    (least.is_finite() && met.0.is_finite() && met.1.is_finite()).then_some(met)
}

/// The way from `at` to `other` where `at` stands inside the box of four `corners` (in order round it), farther than [`AT_POINT`] from each side, and `other` is level or upright
/// with it (within [`AT_POINT`]): the way of the straight leg two boxes side by side share from an end put on the outline a shape draws. `None` otherwise.
pub(super) fn along_leg(corners: &[P; 4], at: P, other: P) -> Option<Dir> {
    let (dx, dy) = (other.0 - at.0, other.1 - at.1);
    let (level, upright) = (dy.abs() <= AT_POINT, dx.abs() <= AT_POINT);
    if !level && !upright {
        return None;
    }
    let twice = route_clear::twice_the_area(corners);
    if !(twice.is_finite() && twice.abs() > SAME) {
        return None;
    }
    let inside = (0..4).all(|i| {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        let side = sub(b, a);
        let length = side.0.hypot(side.1);
        let cross = side.0 * (at.1 - a.1) - side.1 * (at.0 - a.0);
        length > 0.0 && cross * twice.signum() / length > AT_POINT
    });
    if !inside {
        return None;
    }
    if level { Dir::from_vector(dx, 0.0) } else { Dir::from_vector(0.0, dy) }
}

/// 1 for a box whose corners go counterclockwise, -1 clockwise, `None` for one of no area or of corners that are no numbers.
fn winding(corners: &Quad) -> Option<f64> {
    let area = route_clear::twice_the_area(corners);
    (area.is_finite() && area.abs() > SAME).then(|| area.signum())
}

/// Puts the glued points in front of the route `points`, which was made from `sides`: `ends[0]` before the first corner where that is still `sides[0]`, `ends[1]` after the last where
/// that is still `sides[1]`. The piece from the point to its side lies along the first leg, so the corner between them goes. An end with no side (`None`), or a route that the second
/// pass started from another side, is left as it is.
pub(crate) fn joined(points: &mut Vec<P>, ends: [P; 2], sides: [Option<P>; 2]) {
    if let Some(side) = sides[1].filter(|side| points.last().is_some_and(|last| same(*last, *side))) {
        points.reverse();
        put_in_front(points, ends[1], side);
        points.reverse();
    }
    if let Some(side) = sides[0].filter(|side| points.first().is_some_and(|first| same(*first, *side))) {
        put_in_front(points, ends[0], side);
    }
}

/// [`joined`] for one end, at the front of `points`, whose first corner is `side`.
fn put_in_front(points: &mut Vec<P>, end: P, side: P) {
    let along = sub(side, end);
    let straight = points.get(1).is_some_and(|next| {
        let on = sub(*next, side);
        (along.0 * on.1 - along.1 * on.0).abs() < SAME && dot(along, on) > 0.0
    });
    if let Some(first) = points.first_mut().filter(|_| straight) {
        *first = end;
    } else {
        points.insert(0, end);
    }
}

/// The route `points`, whose ends stand at the glued points, as it is seen from `sides`: the first and last corner are the places on the sides, so that the piece from each point to its
/// side is not looked at.
pub(crate) fn from_sides(points: &[P], sides: [Option<P>; 2]) -> Vec<P> {
    let mut seen = points.to_vec();
    if let (Some(side), Some(first)) = (sides[0], seen.first_mut()) {
        *first = side;
    }
    if let (Some(side), Some(last)) = (sides[1], seen.last_mut()) {
        *last = side;
    }
    seen
}

fn same(a: P, b: P) -> bool {
    distance_squared(a, b) < SAME * SAME
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/connect/inner_point/tests.rs"]
mod tests;
