//! The way of a line between two connection points on sides that do not face each other (`docs/commands/connectors.md`, "Round the glued shapes"): the route of rules 1 to 5 where it
//! passes both shapes with room to spare, and else the shortest way round them, with every distance of the line halved together until there is one.

use std::iter::successors;

use super::{Kept, Quad, kept_clear, leaves, runs_near, shortest};
use crate::draw::route::{self, Dir, Lengths, P};

/// How near a leg may pass a shape, for a line that is not laid round the two shapes, and for the first and the last leg of one that is: this share of the distance that the line turns out of a shape.
const PASSING: f64 = 1.0 / 3.0;

/// How often the distances of a line are halved before it has no way round.
const MOST_HALVES: usize = 6;

/// The line from `b`, which it leaves by `u`, to `e`, which it leaves by `v`, for ends on the shapes `begin` and `end`. Where the boxes leave no way with these distances it is the route that
/// [`super::route_clear`] has.
pub(in crate::draw::route) fn by_halves([b, e]: [P; 2], [u, v]: [Dir; 2], [begin, end]: [&Quad; 2], lengths: &Lengths) -> Vec<P> {
    let plain = route::route(b, Some(u), e, Some(v), None, lengths);
    // A box that its end does not leave is nothing to go round, and nothing to pass.
    let boxes = [Some(begin).filter(|quad| leaves(quad, b, u)), Some(end).filter(|quad| leaves(quad, e, v))];
    let passing = |lengths: &Lengths| (lengths.jog.0 * PASSING, lengths.jog.1 * PASSING);
    if passes(&plain, boxes, passing(lengths), passing(lengths)) {
        return plain;
    }
    let kept = Kept { boxes: boxes.into_iter().flatten().collect(), lines: &[] };
    successors(Some(lengths.between_points()), |longer| Some(longer.halved()))
        .take(MOST_HALVES + 1)
        .find_map(|short| {
            shortest((b, u), (e, v), &kept, (short.standoff(u), short.standoff(v)), &short, |points| {
                passes(points, boxes, passing(&short), short.jog)
            })
        })
        .unwrap_or_else(|| kept_clear(plain, (b, u), (e, v), [Some(begin), Some(end)], lengths))
}

/// Whether the line `points` passes the boxes of its begin and its end, each where it is one to go round: its first and its last leg stay `ends` off the box of the other end and out of their own, and
/// every leg between them stays `inner` off both. Each is a distance for upright legs and one for level ones.
fn passes(points: &[P], [begin, end]: [Option<&Quad>; 2], ends: P, inner: P) -> bool {
    let last = points.len().saturating_sub(2);
    points.windows(2).enumerate().all(|(at, leg)| {
        let off = if at == 0 || at == last { ends } else { inner };
        let is_near =
            |quad: Option<&Quad>, is_own: bool| quad.is_some_and(|quad| runs_near(leg[0], leg[1], quad, if is_own { (0.0, 0.0) } else { off }));
        !is_near(begin, at == 0) && !is_near(end, at == last)
    })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/route/route_clear/by_halves/tests.rs"]
mod tests;
