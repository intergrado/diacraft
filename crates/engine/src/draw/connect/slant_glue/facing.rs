//! Where the ends of a right-angle connector DiaCraft routes go when it is glued to the whole of two shapes whose boxes share a stretch of one axis
//! and no line of that stretch meets both outlines near their box sides (after a change;  `docs/commands/connectors.md`, "On a slant or side by side").
//!
//! Each end goes to a connection point on the side of its box that faces the other box: of all such pairs, the two nearest each other, the first of
//! equals (the begin's points in their rows' order, then the end's). No end leaves by a side that faces away, so the route does not turn back across
//! the shape's own lines. A shape with points but none on its facing side offers those not on the side facing away; a shape with none offers the
//! place of its facing side nearest the middle of the other box, where an end on a shape with no point goes. A shape
//! whose points all stand on the side facing away gives `None`, and the ends take the rules of boxes that overlap.

use super::{Box2, NEAR, P, shared_pair, side_middle};
use crate::draw::route::Dir;

/// A connection point this near a side of its box (drawing inches) stands on it: the reach of `glue.rs`'s `AT_POINT`, by which a point on its box's outline leaves by that side.
const ON_SIDE: f64 = 1.0e-4;

/// The places of `points` that stand on side `side` of box `of` or past it; for a shape with none there, those that do not stand on the side facing the other way.
pub(super) fn on_side(of: Box2, side: Dir, points: &[P]) -> Vec<P> {
    let along = |p: P| if side.horizontal() { p.0 } else { p.1 };
    let on = |p: P, at: Dir| (along(p) - along(side_middle(of, at))).abs() <= ON_SIDE;
    let is_past = |p: P| (along(p) - along(side_middle(of, side))) * along(side.vector()) > 0.0;
    let facing: Vec<P> = points.iter().copied().filter(|p| on(*p, side) || is_past(*p)).collect();
    if !facing.is_empty() {
        return facing;
    }
    points.iter().copied().filter(|p| !on(*p, side.opposite())).collect()
}

/// The place of `first` and the place of `second` that are nearest each other, the first of equals: `None` where either holds none, and for numbers that are not ones.
pub(super) fn nearest_pair(first: &[P], second: &[P]) -> Option<(P, P)> {
    let mut best: Option<(f64, P, P)> = None;
    for p in first {
        for q in second {
            let d = (q.0 - p.0).powi(2) + (q.1 - p.1).powi(2);
            if d.is_finite() && best.is_none_or(|(least, _, _)| d < least) {
                best = Some((d, *p, *q));
            }
        }
    }
    best.map(|(_, p, q)| (p, q))
}

/// The places a shape offers an end on side `side` of its box `of`, its connection points being `points` (on the page) and the middle of the other box `toward`.
fn offered(of: Box2, side: Dir, points: &[P], toward: P) -> Vec<P> {
    if !points.is_empty() {
        return on_side(of, side, points);
    }
    let ((lo, hi), at) = (of, side_middle(of, side));
    let within = |v: f64, a: f64, b: f64| v.clamp(a.min(b), a.max(b));
    vec![if side.horizontal() { (at.0, within(toward.1, lo.1, hi.1)) } else { (within(toward.0, lo.0, hi.0), at.1) }]
}

/// The places of the begin, on box `a` whose connection points are `points[0]`, and of the end, on box `b` whose points are `points[1]` (on the page),
/// when the boxes share a stretch of one axis and are apart on the other (see the module's words). `None` for boxes that do not, for a shape whose points all stand on its
/// side that faces away, and for numbers that are not ones.
pub(crate) fn facing_pair(a: Box2, b: Box2, points: [&[P]; 2]) -> Option<(P, P)> {
    let (pa, pb) = shared_pair(a, b)?;
    // `shared_pair` puts both ends at one height on a level leg, and both at one x on an upright one, the boxes being apart along it.
    let toward_b = if (pa.1 - pb.1).abs() <= NEAR {
        if pb.0 > pa.0 { Dir::Right } else { Dir::Left }
    } else if pb.1 > pa.1 {
        Dir::Up
    } else {
        Dir::Down
    };
    let middle = |(lo, hi): Box2| ((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0);
    nearest_pair(&offered(a, toward_b, points[0], middle(b)), &offered(b, toward_b.opposite(), points[1], middle(a)))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/slant_glue/facing/tests.rs"]
mod tests;
