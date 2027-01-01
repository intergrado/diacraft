//! Which of two shapes the leg of a line stands beside, where the line goes round one of them and into the other (`docs/commands/connectors.md`, "Where a line turns"). The leg lies
//! between a turn to one side and a turn to the other, so it can stand anywhere between its two neighbors: the line is as long, and has as many corners, wherever it does.

use super::{ON_EDGE, Stand, Turning};
use crate::draw::route::{Axis, Dir, Lengths, P, ZlegEnd, across, flaws, keeps_ways, sub};
use crate::draw::route_clear::{Quad, clear, extent};

/// The line `points`, which leaves the shape of the first box by `ways[0]` and that of the second by `ways[1]`, with that leg beside the shape that [`Turning::beside`] names, half the space between
/// shapes off it, or half way between the two for a style that turns there. As it is where the rule names no shape, and where the leg would come nearer than that to a shape or to an end there.
pub(in crate::draw::route) fn beside(points: Vec<P>, ways: [Dir; 2], boxes: [&Quad; 2], turning: &Turning, lengths: &Lengths) -> Vec<P> {
    moved(&points, ways, boxes, turning, lengths).unwrap_or(points)
}

fn moved(points: &[P], [u, v]: [Dir; 2], boxes: [&Quad; 2], turning: &Turning, lengths: &Lengths) -> Option<Vec<P>> {
    let first = only_change(points)?;
    let (before, from, to, after) = (*points.get(first.checked_sub(1)?)?, *points.get(first)?, *points.get(first + 1)?, *points.get(first + 2)?);
    let leg = if (from.0 - to.0).abs() < (from.1 - to.1).abs() { Axis::Y } else { Axis::X };
    // Where a place lies across the leg.
    let place = |p: P| if leg == Axis::Y { p.0 } else { p.1 };
    let (start, stop) = (place(before), place(after));
    let is_half_way = turning.turns_half_way();
    let at = if is_half_way {
        half_way(boxes, leg).filter(|at| (at - start) * (stop - at) > 0.0)?
    } else {
        let turns = (first, points.len().checked_sub(first + 2)?);
        let near = turning.beside(leg, Stand::of(boxes[0], boxes[1], across(leg)), turns)?;
        let (low, high) = span(if near == ZlegEnd::Begin { boxes[0] } else { boxes[1] }, leg);
        let off = if leg == Axis::Y { lengths.jog.0 } else { lengths.jog.1 };
        // The first and the last leg of a line are as long as its ends ask for.
        let least = [(first == 1, u), (first + 3 == points.len(), v)].map(|(is_last, way)| if is_last { lengths.standoff(way) } else { 0.0 });
        let has_room = |at: f64| {
            let (out, back) = ((at - start).abs(), (stop - at).abs());
            (out + back - (stop - start).abs()).abs() < ON_EDGE && out > least[0] - ON_EDGE && back > least[1] - ON_EDGE
        };
        let nearest = if near == ZlegEnd::Begin { start } else { stop };
        [low - off, high + off].into_iter().filter(|at| has_room(*at)).min_by(|a, b| (a - nearest).abs().total_cmp(&(b - nearest).abs()))?
    };
    let put = |p: P| if leg == Axis::Y { (at, p.1) } else { (p.0, at) };
    let mut moved = points.to_vec();
    *moved.get_mut(first)? = put(from);
    *moved.get_mut(first + 1)? = put(to);
    // Half way between the two shapes is as far off both as the leg can be.
    let (off, clearance) = if is_half_way { ((0.0, 0.0), 0.0) } else { (lengths.jog, lengths.clearance) };
    let is_off_both = boxes.iter().all(|quad| keeps_off([put(from), put(to)], quad, off));
    (is_off_both && keeps_ways(&moved, u, v) && flaws(&moved) == 0 && clear(&moved, &boxes, clearance)).then_some(moved)
}

/// The place half way between the two boxes across a leg along `leg`, if they leave room between them there.
fn half_way(boxes: [&Quad; 2], leg: Axis) -> Option<f64> {
    let [begin, end] = boxes.map(|quad| span(quad, leg));
    let (low, high) = if begin.1 < end.0 { (begin.1, end.0) } else { (end.1, begin.0) };
    (low < high).then_some((low + high) / 2.0)
}

/// Where a box starts and stops across a leg along `leg`.
fn span(quad: &Quad, leg: Axis) -> (f64, f64) {
    let (left, bottom, right, top) = extent(quad);
    if leg == Axis::Y { (left, right) } else { (bottom, top) }
}

/// The place in `points` of the leg between the last turn to one side and the first to the other, of a line that changes sides once. `None` for every other line.
fn only_change(points: &[P]) -> Option<usize> {
    let turns: Vec<bool> = points
        .windows(3)
        .map(|w| {
            let (a, b) = (sub(w[1], w[0]), sub(w[2], w[1]));
            a.0 * b.1 - a.1 * b.0 > 0.0
        })
        .collect();
    let mut changes = turns.windows(2).enumerate().filter(|(_, pair)| pair[0] != pair[1]).map(|(at, _)| at + 1);
    let only = changes.next()?;
    changes.next().is_none().then_some(only)
}

/// Whether the leg from `a` to `b` stays `off` or more from the box, across and up and down.
fn keeps_off([a, b]: [P; 2], quad: &Quad, off: (f64, f64)) -> bool {
    let (left, bottom, right, top) = extent(quad);
    let (x, y) = ((a.0.min(b.0), a.0.max(b.0)), (a.1.min(b.1), a.1.max(b.1)));
    x.1 < left - off.0 + ON_EDGE || x.0 > right + off.0 - ON_EDGE || y.1 < bottom - off.1 + ON_EDGE || y.0 > top + off.1 - ON_EDGE
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/route/turn/beside/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/route/turn/beside/kani_proofs.rs"]
mod kani_proofs;
