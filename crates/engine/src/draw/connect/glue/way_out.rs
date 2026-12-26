//! The way out of a connection point that has a direction: an ordinary point faces into its shape, and a drawing of DiaCraft 0.3.0 and before has points that face out of it. Of
//! the direction and its opposite, the way out is the one that leaves the shape's box by the shorter way.

use diacraft_doc::{ShapeRef, SheetRef};

use super::{AT_POINT, NEAR_SIDE, PointWay, on_segment};
use crate::draw::read::{ConnectionPoint, Reader};
use crate::draw::route::{Dir, P, distance_squared, dot, sub};

/// The least cosine of a direction with a side's outward normal that crosses that side: less is a direction along the side.
const ALONG: f64 = 1.0e-6;

/// One side of a box: its two ends and the unit normal out of the box.
type Side = (P, P, P);

/// The way a connector leaves shape `target` from its point `point`, whose own direction is `own` on the nearest axis: the one of the direction and its opposite that is out of the shape's box
/// sooner, on the box, inside it or outside, and `own` where both take as long. `None` for a point at the exact middle of the shape, whose direction says nothing of the way out: its end is a
/// free end. A direction along the side the point stands on, and a point of a shape with no box, keep `own`.
pub(super) fn of_direction(reader: &Reader<'_>, target: &ShapeRef, point: &ConnectionPoint, own: Dir) -> Option<PointWay> {
    let as_written = Some(PointWay { dir: own, from_outline: false, inner: false });
    let corners = reader.corners(target);
    if has_no_box(reader, target, &corners) {
        return as_written;
    }
    let at = (point.x, point.y);
    let [first, _, opposite, _] = corners;
    let middle = ((first.0 + opposite.0) / 2.0, (first.1 + opposite.1) / 2.0);
    if distance_squared(at, middle) <= AT_POINT * AT_POINT {
        return None;
    }
    let length = point.dir_x.hypot(point.dir_y);
    let written = (point.dir_x / length, point.dir_y / length);
    let back = (-written.0, -written.1);
    let sides = sides_of(&corners, middle);
    if runs_along(&sides, at, written) || way_in_box(&sides, at, back) + AT_POINT >= way_in_box(&sides, at, written) {
        return as_written;
    }
    Dir::from_vector(back.0, back.1).map(|dir| PointWay { dir, from_outline: false, inner: false })
}

/// Whether shape `target`, whose box has the four `corners`, has no side for a connector to leave by: a connector or another one-dimensional shape, or a box with no area. A symbol that draws open
/// lines, such as an AC source, has its box as any other shape of two dimensions.
pub(super) fn has_no_box(reader: &Reader<'_>, target: &ShapeRef, corners: &[P; 4]) -> bool {
    !has_area(corners) || reader.is_one_d(&SheetRef::Shape(target.clone()))
}

/// Whether a box of four corners in order round it has an area: it is not a line or a point, and its corners are numbers.
fn has_area(corners: &[P; 4]) -> bool {
    let twice = crate::draw::route_clear::twice_the_area(corners);
    twice.is_finite() && twice.abs() > NEAR_SIDE
}

/// The four sides of the box of `corners`, whose middle is `middle`.
fn sides_of(&[c0, c1, c2, c3]: &[P; 4], middle: P) -> [Side; 4] {
    [(c0, c1), (c1, c2), (c2, c3), (c3, c0)].map(|(a, b)| {
        let side = sub(b, a);
        let length = side.0.hypot(side.1);
        let normal = (side.1 / length, -side.0 / length);
        let out = if dot(normal, sub(a, middle)) >= 0.0 { normal } else { (-normal.0, -normal.1) };
        (a, b, out)
    })
}

/// Whether `at` stands on the box (within [`AT_POINT`]) and `way` runs along every side it stands on.
fn runs_along(sides: &[Side; 4], at: P, way: P) -> bool {
    let mut on = sides.iter().filter(|(a, b, _)| distance_squared(on_segment(*a, *b, at), at) <= AT_POINT * AT_POINT).peekable();
    on.peek().is_some() && on.all(|(_, _, out)| dot(*out, way).abs() <= ALONG)
}

/// How far from `at` along the unit vector `way` the line is still in the box for the last time: nothing where it never is from there on.
fn way_in_box(sides: &[Side; 4], at: P, way: P) -> f64 {
    let (mut from, mut to) = (0.0_f64, f64::INFINITY);
    for (a, _, out) in sides {
        let (beyond, outward) = (dot(sub(at, *a), *out), dot(way, *out));
        if outward > ALONG {
            to = to.min(-beyond / outward);
        } else if outward < -ALONG {
            from = from.max(-beyond / outward);
        } else if beyond > AT_POINT {
            return 0.0;
        }
    }
    if from <= to && to.is_finite() { to } else { 0.0 }
}
