//! The step of a line with one corner between two shapes side by side whose leg at the corner would be too short (`docs/commands/connectors.md`, "On a slant or side by side").

use super::turn::ON_EDGE;
use super::{Dir, Lengths, P};
use crate::draw::route_clear::Quad;

/// The line from `begin` to `end` with one corner, which leaves the two shapes of the boxes `quads` by `ways`, where its last leg is shorter than what a line asks for past its turn: before the
/// box of the end it steps back and goes round the edge of that box, half the space between shapes off it, so that the last leg has that length. Where the first leg is too short it does the
/// same after the box of the begin. `None` where both legs are long enough, and for ways that do not meet at a corner.
pub(in crate::draw) fn step_back([begin, end]: [P; 2], [out, back]: [Dir; 2], quads: [Option<&Quad>; 2], lengths: &Lengths) -> Option<Vec<P>> {
    if out.horizontal() == back.horizontal() {
        return None;
    }
    let corner = if out.horizontal() { (end.0, begin.1) } else { (begin.0, end.1) };
    let is_short = |from: P, way: Dir| ahead(from, way, corner) < lengths.node_of(way) - ON_EDGE;
    if is_short(end, back) {
        return stepped((begin, out), (end, back), quads[1]?, lengths);
    }
    if is_short(begin, out) {
        let mut points = stepped((end, back), (begin, out), quads[0]?, lengths)?;
        points.reverse();
        return Some(points);
    }
    None
}

/// The line out of `from` that steps back before the box `quad` and enters it at `at`, which it leaves by.
fn stepped((from, out): (P, Dir), (at, by): (P, Dir), quad: &Quad, lengths: &Lengths) -> Option<Vec<P>> {
    // The side of the box that the line comes to, measured from where it starts.
    let room = quad.iter().map(|corner| ahead(from, out, *corner)).fold(f64::INFINITY, f64::min);
    if !(room.is_finite() && room > 0.0) {
        return None;
    }
    let before = onward(from, out, room - lengths.standoff(out).min(room / 2.0));
    let beyond = onward(at, by, lengths.standoff(by));
    let turn = if out.horizontal() { (before.0, beyond.1) } else { (beyond.0, before.1) };
    Some(vec![from, before, turn, beyond, at])
}

/// How far `to` lies ahead of `from` along `way`, less than nothing behind it.
fn ahead(from: P, way: Dir, to: P) -> f64 {
    match way {
        Dir::Right => to.0 - from.0,
        Dir::Left => from.0 - to.0,
        Dir::Up => to.1 - from.1,
        Dir::Down => from.1 - to.1,
    }
}

/// The place `length` from `from` along `way`.
fn onward(from: P, way: Dir, length: f64) -> P {
    let (x, y) = way.vector();
    (from.0 + x * length, from.1 + y * length)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/step_back/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/route/step_back/kani_proofs.rs"]
mod kani_proofs;
