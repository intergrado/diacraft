//! The first path of a connector with an end glued to a point of a connector or a line (`docs/commands/connectors.md`, "An end on a line").
//!
//! An end on a line may leave its point by more than one way, so each pair of ways is tried by the rules of [`crate::draw::route`], and the path that runs along no line, is the shortest
//! and has the fewest corners is taken.

use super::line_end::{Leg, WAYS, crossings, length_along};
use super::turn::{Stand, Turning};
use super::{Dir, Lengths, P, directions, dot, flaws, keeps_ways, near, run_of, sub};
use crate::draw::connectors::EndFacts;
use crate::draw::route_clear::{Kept, Quad, around, crosses, obstacles, route_clear};

/// Two lengths nearer than this, in drawing units, are one.
const SAME: f64 = 1.0e-9;

/// A path between the two ends by one pair of ways, and what it is judged by.
struct Tried {
    points: Vec<P>,
    ways: [Option<Dir>; 2],
    /// It does not leave and come in by its ways, runs back over itself, or goes through a shape at one of its ends.
    is_flawed: bool,
    /// How much of it lies on the lines its ends are on.
    along: f64,
    price: f64,
    crossings: usize,
}

impl Tried {
    /// Whether this path is taken before `other`: of two alike, the first tried stays.
    fn is_better(&self, other: &Tried) -> bool {
        if self.is_flawed != other.is_flawed {
            return other.is_flawed;
        }
        if (self.along - other.along).abs() > SAME {
            return self.along < other.along;
        }
        if (self.price - other.price).abs() > SAME { self.price < other.price } else { self.crossings < other.crossings }
    }
}

/// The path from `b` to `e`, whose ends are `ends` and which turns as `turning` says (half way with none), and the way that each end leaves by; `None` when neither end is on a line, or when they are at one place.
pub(in crate::draw) fn line_route(
    [b, e]: [P; 2],
    ends: [&EndFacts; 2],
    turning: Option<&Turning>,
    lengths: &Lengths,
) -> Option<(Vec<P>, [Option<Dir>; 2])> {
    let lines: Vec<Leg> = ends.iter().filter_map(|end| end.line.as_ref()).flat_map(|line| line.legs.iter().copied()).collect();
    let is_place = |p: P| p.0.is_finite() && p.1.is_finite();
    if ends.iter().all(|end| end.line.is_none()) || !is_place(b) || !is_place(e) || near(b, e) {
        return None;
    }
    let quads = ends.map(|end| end.quad.as_ref());
    let [from, to] = [ways(ends[0], sub(e, b)), ways(ends[1], sub(b, e))];
    let mut best: Option<Tried> = None;
    for pair in from.iter().flat_map(|u| to.iter().map(move |v| [*u, *v])) {
        let tried = by_ways([b, e], pair, quads, &lines, (turning, lengths));
        if best.as_ref().is_none_or(|best| tried.is_better(best)) {
            best = Some(tried);
        }
    }
    best.map(|best| (best.points, best.ways))
}

/// The ways an end may leave by, the other end lying in the direction `toward`: those of an end on a line, the one that faces the other end most first; the way the point of any other end
/// faces; and for an end that is free the way rule 1 gives it, then each way.
fn ways(end: &EndFacts, toward: P) -> Vec<Option<Dir>> {
    let Some(line) = &end.line else {
        return match end.dir {
            Some(dir) => vec![Some(dir)],
            None => std::iter::once(None).chain(WAYS.map(Some)).collect(),
        };
    };
    let mut ways = line.ways.clone();
    ways.sort_by(|a, b| dot(b.vector(), toward).total_cmp(&dot(a.vector(), toward)));
    ways.into_iter().map(Some).collect()
}

/// The path by one pair of ways: the route of rules 1 to 7, and where that is flawed or runs along a line, the shortest way round that does so least. For the table of the turns an end on a
/// line is a box of no size at its place (ours).
fn by_ways(
    [b, e]: [P; 2],
    ways: [Option<Dir>; 2],
    quads: [Option<&Quad>; 2],
    lines: &[Leg],
    (turning, lengths): (Option<&Turning>, &Lengths),
) -> Tried {
    let (u, v) = directions(b, ways[0], e, ways[1]);
    let judged = |points: Vec<P>| Tried {
        is_flawed: !keeps_ways(&points, u, v) || flaws(&points) > 0 || crosses(&points, b, Some(u), e, Some(v), quads[0], quads[1]),
        along: length_along(&points, lines),
        price: lengths.price(&points),
        crossings: crossings(&points, lines),
        points,
        ways,
    };
    let stand = || Stand::of(quads[0].unwrap_or(&[b; 4]), quads[1].unwrap_or(&[e; 4]), run_of(u));
    let near_end = turning.filter(|_| u == v.opposite()).and_then(|turning| turning.near(run_of(u), stand(), false));
    let first = judged(route_clear(b, ways[0], e, ways[1], quads, near_end, lengths));
    if !first.is_flawed && first.along <= SAME {
        return first;
    }
    let kept = Kept { boxes: obstacles(quads, (b, u), (e, v)), lines };
    match around(b, u, e, v, &kept, lengths).map(judged) {
        Some(round) if round.is_better(&first) => round,
        _ => first,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/line_route/tests.rs"]
mod tests;
