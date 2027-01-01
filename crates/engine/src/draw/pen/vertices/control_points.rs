//! The points of a row that are not its vertex and are dragged: the inner control points of a `NURBSTo` row, which keeps its count, degree,
//! knots and weights, and the four ends of an `Ellipse` row's two axes, numbered from 1 (the two ends the row holds, then the two across the centre from them). A drag of an end of
//! an axis turns the axis to the place it is let go; the other axis stays square to it with its own length, or, for a file's row whose axes are not square, as it is.

use kurbo::{Point, Vec2};

use super::read::{Model, WRITTEN};
use super::write::Change;
use super::{P, replaced};
use crate::draw::Problem;
use crate::draw::shapeops::CRow;

/// Under this cosine of the angle between them, the two axes of an ellipse are square to each other.
const SQUARE: f64 = 1.0e-6;

/// The control points of a row, in the shape's own frame: none for a row that has none of its own.
pub(super) fn points_of(row: &CRow) -> Vec<Point> {
    match row {
        CRow::Nurbs { points, .. } => points.iter().map(|(p, _, _)| *p).collect(),
        CRow::Ellipse { centre, first, second } => vec![*first, *second, mirrored(*centre, *first), mirrored(*centre, *second)],
        _ => Vec::new(),
    }
}

/// The cells of a row that a listing asks to be free before it calls the row's marks editable.
pub(super) fn cells_of(row: &CRow) -> &'static [&'static str] {
    match row {
        CRow::Nurbs { .. } => &["X", "Y", "E"],
        CRow::Ellipse { .. } => &["X", "Y", "A", "B", "C", "D"],
        _ => &["X", "Y"],
    }
}

/// `p` across `centre` from where it is.
fn mirrored(centre: Point, p: Point) -> Point {
    Point::new(2.0 * centre.x - p.x, 2.0 * centre.y - p.y)
}

/// The row with the control point `point` (from 1, one of [`points_of`]'s) at `to`.
fn with_point(row: &CRow, point: usize, to: Point) -> Result<CRow, &'static str> {
    let index = point.checked_sub(1).ok_or("there is no control point of that number")?;
    match row {
        CRow::Nurbs { to: end, knots, last_knot, degree, points } => {
            let mut points = points.clone();
            points.get_mut(index).ok_or("there is no control point of that number")?.0 = to;
            Ok(CRow::Nurbs { to: *end, knots: *knots, last_knot: *last_knot, degree: *degree, points })
        }
        CRow::Ellipse { centre, first, second } if index < 4 => {
            // Ends 1 and 3 belong to the first axis, ends 2 and 4 to the second; an end across the centre moves the row's own end the other way.
            let stored = if index >= 2 { mirrored(*centre, to) } else { to };
            let (dragged, other) = if index % 2 == 0 { (*first, *second) } else { (*second, *first) };
            let (mine, theirs) = turned(*centre, dragged, other, stored)?;
            let (first, second) = if index % 2 == 0 { (mine, theirs) } else { (theirs, mine) };
            Ok(CRow::Ellipse { centre: *centre, first, second })
        }
        _ => Err("the row has no control point"),
    }
}

/// The two ends a row holds after the one at `end` goes to `to`: the other keeps its length and stays square to the axis that moved, on the side it was on.
fn turned(centre: Point, end: Point, other: Point, to: Point) -> Result<(Point, Point), &'static str> {
    let (u, v, moved) = (end - centre, other - centre, to - centre);
    let scale = 1.0 + u.hypot() + v.hypot();
    if !moved.hypot().is_finite() || moved.hypot() <= 1.0e-9 * scale {
        return Err("the axis of the ellipse would have no length");
    }
    let lengths = u.hypot() * v.hypot();
    if !(lengths > 0.0 && (u.dot(v) / lengths).abs() <= SQUARE) {
        return Ok((to, other));
    }
    let side = if u.cross(v) < 0.0 { -1.0 } else { 1.0 };
    let across = Vec2::new(-moved.y, moved.x) * (side * v.hypot() / moved.hypot());
    Ok((to, centre + across))
}

/// What moving the control point `point` of row `at` of the section `si` to `to` (drawing units on the page) makes.
pub(super) fn plan(model: &Model, si: usize, at: usize, point: u32, to: P) -> Result<Change, Problem> {
    let sec = model.sections.get(si).ok_or_else(|| Problem::failed("the section went away"))?;
    let vr = model.row(si, at)?;
    let count = points_of(&vr.row).len();
    let number = usize::try_from(point).unwrap_or(usize::MAX);
    if count == 0 || number == 0 || number > count {
        return Err(Problem::bad(format!("row {} of shape {} has no control point {point}: it has {count}", vr.ix, model.id)));
    }
    model.require_free(si, vr, &WRITTEN)?;
    let row = with_point(&vr.row, number, model.down(to)).map_err(Problem::bad)?;
    Ok(Change { section: si, rows: replaced(sec, at, &row), removed: Vec::new(), renumbered: Vec::new() })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/pen/vertices/control_points/tests.rs"]
mod tests;
