//! The route of a line between two ends on shapes that face each other (items 1 to 5): four points where the end lies ahead, straight
//! back where one place lies in the other shape, and round the two shapes else.

use super::turn::{ON_EDGE, Stand, Turning};
use super::{Axis, Dir, EPS, Lengths, P, ZlegEnd, across, crossing, dot, flaws, keeps_ways, length_of, run_of, step, sub, tidy, z_across};
use crate::draw::route_clear::{Quad, clear, extent, holds, kept_clear, obstacles};

/// What the two ends of a line are glued to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum On {
    /// A connection point each.
    Points,
    /// The whole of a shape each, on the sides that the routing style takes.
    Sides,
    /// Any other two places.
    Mixed,
}

/// The route from `b`, which its line leaves by `u`, to `e` on the shape of the second box, which it enters the same way.
pub(super) fn facing(b: P, u: Dir, e: P, boxes: [&Quad; 2], on: On, turning: &Turning, lengths: &Lengths) -> Vec<P> {
    let run = run_of(u);
    let ahead = dot(sub(e, b), u.vector());
    let stand = Stand::of(boxes[0], boxes[1], run);
    let is_in_line = apart(b, e, across(run)) < ON_EDGE;
    let is_level = run != turning.upright;
    if ahead <= ON_EDGE {
        // A connector from a shape to itself goes round it.
        if boxes[0] != boxes[1] && (holds(boxes[0], e) || holds(boxes[1], b)) {
            return if is_in_line { vec![b, e] } else { back(b, u, e, lengths) };
        }
        if let Some(points) = round(b, u, e, boxes, is_level, lengths) {
            return points;
        }
    } else if !is_in_line
        && turning.is_flowchart()
        && on == On::Points
        && stand.room >= -ON_EDGE
        && !lengths.has_room(u, ahead)
        && let Some(points) = round(b, u, e, boxes, is_level, lengths)
    {
        return points;
    }
    let near = turning.near(run, stand, on == On::Sides);
    let points = if ahead > ON_EDGE && is_in_line {
        vec![b, e]
    } else if ahead > ON_EDGE {
        four_points(b, u, e, near, (on != On::Points).then_some(stand), turning, lengths)
    } else {
        super::route(b, Some(u), e, Some(u.opposite()), near, lengths)
    };
    kept_clear(points, (b, u), (e, u.opposite()), boxes.map(Some), lengths)
}

/// Four points from `b`, which the line leaves by `u`, to `e` ahead of it, the middle leg near the end `near`, or half way with none ([`Turning::turn`]). `stand` is where the two shapes stand, given for
/// a line with an end on no point.
pub(super) fn four_points(b: P, u: Dir, e: P, near: Option<ZlegEnd>, stand: Option<Stand>, turning: &Turning, lengths: &Lengths) -> Vec<P> {
    let (from, to) = if u.horizontal() { (b.0, e.0) } else { (b.1, e.1) };
    let turn = turning.turn(u, (to - from).abs(), near, stand, lengths);
    tidy(z_across(b, u, e, crossing(from, to, turn)))
}

/// How far `a` and `b` are apart along `axis`.
fn apart(a: P, b: P, axis: Axis) -> f64 {
    let d = sub(b, a);
    if axis == Axis::X { d.0.abs() } else { d.1.abs() }
}

/// Straight back from `b` to a standoff before `e`, across, and in.
fn back(b: P, u: Dir, e: P, lengths: &Lengths) -> Vec<P> {
    let before = step(e, u, -lengths.standoff(u));
    z_across(b, u, e, if u.horizontal() { before.0 } else { before.1 })
}

/// The shortest way round the two boxes: out of `b` by `u`, across, back beside one of the boxes, across, and into `e` the same way. Every leg along a side of a box stands a standoff off it.
/// Of two ways as long the inner leg stands beside the end's box where the line leaves level on the page (`is_level`), and beside the begin's where it leaves upright. `None` where no such way
/// is clear, and for an end that has no box to leave.
fn round(b: P, u: Dir, e: P, boxes: [&Quad; 2], is_level: bool, lengths: &Lengths) -> Option<Vec<P>> {
    let kept = obstacles(boxes.map(Some), (b, u), (e, u.opposite()));
    if kept.len() < 2 {
        return None;
    }
    // The route is worked out for a line along x; one along y is the same with the two changed over.
    let lies = u.horizontal();
    let turned = |p: P| if lies { p } else { (p.1, p.0) };
    let spans = boxes.map(|quad| {
        let (left, bottom, right, top) = extent(quad);
        if lies { ((left, right), (bottom, top)) } else { ((bottom, top), (left, right)) }
    });
    let (out, off) = if lies { (lengths.standoff.0, lengths.jog.1) } else { (lengths.standoff.1, lengths.jog.0) };
    let sign = if matches!(u, Dir::Right | Dir::Up) { 1.0 } else { -1.0 };
    let (from, to) = (turned(b), turned(e));
    let (first, last) = (from.0 + sign * out, to.0 - sign * out);
    let past = spans.map(|((low, high), _)| if sign > 0.0 { high + out } else { low - out });
    let before = spans.map(|((low, high), _)| if sign > 0.0 { low - out } else { high + out });
    let firsts: Vec<f64> = [first, past[0], past[1]].into_iter().filter(|x| sign * (x - first) >= -EPS).collect();
    let lasts: Vec<f64> = [last, before[0], before[1]].into_iter().filter(|x| sign * (last - x) >= -EPS).collect();
    let beside = if is_level { [spans[1].1, spans[0].1] } else { [spans[0].1, spans[1].1] };
    let mut best: Option<(f64, Vec<P>)> = None;
    for y in beside.into_iter().flat_map(|(low, high)| [high + off, low - off]) {
        for &x in &firsts {
            for &w in &lasts {
                let points: Vec<P> = [from, (x, from.1), (x, y), (w, y), (w, to.1), to].map(turned).to_vec();
                let price = length_of(&points);
                if !price.is_finite() || best.as_ref().is_some_and(|(least, _)| price >= least - ON_EDGE) {
                    continue;
                }
                let points = tidy(points);
                if keeps_ways(&points, u, u.opposite()) && flaws(&points) == 0 && clear(&points, &kept, lengths.clearance) {
                    best = Some((price, points));
                }
            }
        }
    }
    best.map(|(_, points)| points)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/facing/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/route/facing/kani_proofs.rs"]
mod kani_proofs;
