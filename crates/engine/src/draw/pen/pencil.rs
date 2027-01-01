//! The Pencil: one stroke becomes one segment, an arc or a straight line between its two ends ( `docs/commands/draw.md`).
//!
//! The stroke is an **arc** where it stays on one side of its chord (a tremble within the tolerance aside), stands at least [`LEAST_HEIGHT_SHARE`] of the chord from it and
//! follows the circle through the two ends and its farthest place. Else it is the **straight line** from its first point to its last: a corner, a zigzag and an S are lines. A
//! stroke that ends where it began has no chord, and makes no shape. [`arc_row`] writes the arc of a bow, which is positive to the right of the way the pencil went.

use kurbo::Point;

use super::shapes::arc_row;
use super::{Drawn, LEAST_SIDE, P, bounds};
use crate::draw::Problem;
use crate::draw::shapeops::CRow;

/// The least height of an arc over its chord, as a share of the chord: a bow under it is a straight line.
const LEAST_HEIGHT_SHARE: f64 = 0.11;

/// How far a stroke may leave the circle of its arc, as a share of the arc's height, before it is a straight line.
const MOST_STRAY_SHARE: f64 = 0.25;

/// The points with each one that is the one before it left out, so that a stroke is a run of different places.
pub(super) fn distinct(points: &[P]) -> Vec<P> {
    let mut out: Vec<P> = Vec::with_capacity(points.len());
    for p in points {
        if out.last().is_none_or(|q| (q.0 - p.0).hypot(q.1 - p.1) > 1.0e-9) {
            out.push(*p);
        }
    }
    out
}

/// The segment that stands for the stroke `points`, within `tolerance` inches of tremble.
pub(super) fn draw(points: &[P], tolerance: f64) -> Result<Drawn, Problem> {
    let p = distinct(points);
    let (Some(first), Some(last)) = (p.first().copied(), p.last().copied()) else {
        return Err(Problem::bad("a stroke needs at least two points"));
    };
    let reach = p.iter().map(|q| dist(*q, first)).fold(0.0, f64::max);
    if p.len() < 2 || reach < LEAST_SIDE {
        return Err(Problem::bad(format!("draw a stroke at least {LEAST_SIDE} inch long")));
    }
    if ends_where_it_began(dist(first, last), reach, tolerance) {
        return Err(Problem::bad("a Pencil stroke that ends where it began makes no shape: draw to another place, or use the Ellipse tool"));
    }
    let end = Point::new(last.0, last.1);
    let rows = vec![CRow::Move(Point::new(first.0, first.1)), arc_of(&p, first, last, tolerance).unwrap_or(CRow::Line(end))];
    let rect = bounds::bounds(&rows).ok_or_else(|| Problem::failed("the stroke has no extent"))?;
    Ok(Drawn { rows, closed: false, rect })
}

/// Whether a stroke whose ends are `chord` apart and which went as far as `reach` from its first point ends where it began: on the same place, or within the tolerance of it
/// after it went away.
fn ends_where_it_began(chord: f64, reach: f64, tolerance: f64) -> bool {
    chord < LEAST_SIDE || (chord <= tolerance && reach > 2.0 * tolerance)
}

/// Whether a stroke that stands `height` from its chord of `chord` inches is high enough to be an arc. The bound between an arc and a line is ours.
fn stands_high_enough(height: f64, chord: f64) -> bool {
    height >= LEAST_HEIGHT_SHARE * chord
}

/// Whether the stroke `p` stays near the circle of centre `c` and radius `r`, within a share of the arc's `height`.
fn follows(p: &[P], c: P, r: f64, height: f64) -> bool {
    p.iter().all(|q| (dist(*q, c) - r).abs() <= MOST_STRAY_SHARE * height)
}

/// The arc from `a` to `b` that the stroke `p` is, if it stays on one side of the chord, stands far enough from it and follows the circle through the ends and its farthest place.
fn arc_of(p: &[P], a: P, b: P, tolerance: f64) -> Option<CRow> {
    let chord = dist(a, b);
    // The unit normal to the right of the way from `a` to `b`.
    let n = ((b.1 - a.1) / chord, -(b.0 - a.0) / chord);
    let (mut right, mut left) = ((a, 0.0_f64), (a, 0.0_f64));
    for q in p {
        let s = (q.0 - a.0) * n.0 + (q.1 - a.1) * n.1;
        if s > right.1 {
            right = (*q, s);
        } else if -s > left.1 {
            left = (*q, -s);
        }
    }
    let (apex, height, other, side) = if right.1 >= left.1 { (right.0, right.1, left.1, 1.0) } else { (left.0, left.1, right.1, -1.0) };
    if !(other <= tolerance && stands_high_enough(height, chord)) {
        return None;
    }
    let (c, r) = circle_through(a, apex, b)?;
    if !follows(p, c, r, height) {
        return None;
    }
    let bow = bow_of(a, b, c, r, side)?;
    if (bow.abs() - height).abs() > MOST_STRAY_SHARE * height {
        return None;
    }
    Some(arc_row(Point::new(a.0, a.1), Point::new(b.0, b.1), bow))
}

fn dist(a: P, b: P) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// The circle through three points: its centre and radius, or `None` when they are in a line (or one is not a number).
fn circle_through(a: P, b: P, c: P) -> Option<(P, f64)> {
    let d = 2.0 * (a.0 * (b.1 - c.1) + b.0 * (c.1 - a.1) + c.0 * (a.1 - b.1));
    if d == 0.0 || !d.is_finite() {
        return None;
    }
    let (a2, b2, c2) = (a.0 * a.0 + a.1 * a.1, b.0 * b.0 + b.1 * b.1, c.0 * c.0 + c.1 * c.1);
    let ux = (a2 * (b.1 - c.1) + b2 * (c.1 - a.1) + c2 * (a.1 - b.1)) / d;
    let uy = (a2 * (c.0 - b.0) + b2 * (a.0 - c.0) + c2 * (b.0 - a.0)) / d;
    let r = dist((ux, uy), a);
    (ux.is_finite() && uy.is_finite() && r.is_finite() && r > 0.0).then_some(((ux, uy), r))
}

/// The bow of the circular arc from `a` to `b` that goes round the circle of centre `c` and radius `r` on the side of the chord `side` is on: the signed distance of
/// the arc's middle from the chord's, positive to the right of the way from `a` to `b`. `side` is the signed distance of a point of the arc from the chord line along the right-hand normal.
fn bow_of(a: P, b: P, c: P, r: f64, side: f64) -> Option<f64> {
    let chord = dist(a, b);
    if !(chord > 0.0 && chord.is_finite()) {
        return None;
    }
    // The unit normal to the right of travel: (dy, -dx) / c.
    let n = ((b.1 - a.1) / chord, -(b.0 - a.0) / chord);
    let middle = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let t = (c.0 - middle.0) * n.0 + (c.1 - middle.1) * n.1;
    let sigma = if side >= 0.0 { 1.0 } else { -1.0 };
    let bow = t + sigma * r;
    bow.is_finite().then_some(bow)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/pen/pencil/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/pen/pencil/kani_proofs.rs"]
mod kani_proofs;
