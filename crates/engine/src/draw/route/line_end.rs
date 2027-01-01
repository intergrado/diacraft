//! An end of a connector that is glued to a point of a connector or a line (`docs/commands/connectors.md`, "An end on a line"): the ways it may leave that point by, and
//! the legs of the line, which its route may not run along.

use super::{Dir, P, distance, dot, sub};

/// A way that goes less than this far across a line for each unit along it runs along the line.
const ACROSS: f64 = 0.25;

/// How far a point may be from the path of its line and stand on it, in paper inches: what a flattened curve and the places a file writes leave.
const ON_PATH: f64 = 0.01;

/// The most level and upright legs of a line that a route is held off: a line that a person or DiaCraft drew has fewer.
const MAX_LEGS: usize = 64;

/// How far apart two level or two upright legs may be and lie on one line, in drawing units.
const ONE_LINE: f64 = 1.0e-6;

/// The four ways, in the order they are tried.
pub(super) const WAYS: [Dir; 4] = [Dir::Right, Dir::Up, Dir::Left, Dir::Down];

/// An end of a connector that is glued to a point of a connector or a line.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::draw) struct LineEnd {
    /// The ways the end may leave its point by: at least one.
    pub(in crate::draw) ways: Vec<Dir>,
    /// The level and the upright legs of the line.
    pub(in crate::draw) legs: Vec<Leg>,
}

/// A straight leg of a path, from one end to the other.
pub(in crate::draw) type Leg = (P, P);

impl LineEnd {
    /// The end at `at` on the line whose drawn path is `pieces`, in one frame and in drawing units, `per_inch` of them to a paper inch. The way `own` that its point faces is its only one;
    /// a point that faces no way is left by each way that does not run along the line there, and by any way where the line leaves none.
    pub(in crate::draw) fn new(pieces: &[Vec<P>], at: P, own: Option<Dir>, per_inch: f64) -> LineEnd {
        let legs = || pieces.iter().flat_map(|piece| piece.windows(2)).filter_map(|leg| Some((*leg.first()?, *leg.get(1)?)));
        let ways =
            own.map_or_else(|| ways_off(&legs().flat_map(|leg| leaving(leg, at, ON_PATH * per_inch)).flatten().collect::<Vec<P>>()), |own| vec![own]);
        LineEnd { ways, legs: legs().filter(|leg| is_level(*leg) || is_upright(*leg)).take(MAX_LEGS).collect() }
    }
}

/// The ways that run along none of `lines`, the directions in which the line goes on from the point; every way where that is none.
fn ways_off(lines: &[P]) -> Vec<Dir> {
    let free: Vec<Dir> = WAYS.into_iter().filter(|way| !lines.iter().any(|line| runs_along(*line, *way))).collect();
    if free.is_empty() { WAYS.to_vec() } else { free }
}

/// Whether the way `way` runs along a line that goes on in the direction `line`.
fn runs_along(line: P, way: Dir) -> bool {
    let (ahead, across) = (dot(line, way.vector()), if way.horizontal() { line.1.abs() } else { line.0.abs() });
    ahead > 0.0 && across < ACROSS * ahead
}

/// The directions in which `leg` goes on from `at`, to each of its ends that is not `at` itself; none for a leg that `at` is not on. Places nearer than `reach` are one place.
fn leaving(leg: Leg, at: P, reach: f64) -> [Option<P>; 2] {
    let along = sub(leg.1, leg.0);
    let squared = dot(along, along);
    let share = if squared > 0.0 { (dot(sub(at, leg.0), along) / squared).clamp(0.0, 1.0) } else { 0.0 };
    let nearest = (leg.0.0 + along.0 * share, leg.0.1 + along.1 * share);
    if distance(nearest, at) > reach {
        return [None; 2];
    }
    [leg.0, leg.1].map(|end| (distance(end, at) > reach).then(|| sub(end, at)))
}

fn is_level(leg: Leg) -> bool {
    (leg.0.1 - leg.1.1).abs() < ONE_LINE
}

fn is_upright(leg: Leg) -> bool {
    (leg.0.0 - leg.1.0).abs() < ONE_LINE
}

/// How much of the route `points` lies on the legs `lines`.
pub(super) fn length_along(points: &[P], lines: &[Leg]) -> f64 {
    if lines.is_empty() {
        return 0.0;
    }
    let legs = points.windows(2).filter_map(|leg| Some((*leg.first()?, *leg.get(1)?)));
    legs.flat_map(|leg| lines.iter().map(move |line| shared(leg, *line))).sum()
}

/// How much of the leg `a` lies on the leg `b`: nothing unless both are level, or both upright, and on one line.
fn shared(a: Leg, b: Leg) -> f64 {
    let overlap = |a: (f64, f64), b: (f64, f64)| (a.0.max(a.1).min(b.0.max(b.1)) - a.0.min(a.1).max(b.0.min(b.1))).max(0.0);
    if is_level(a) && is_level(b) && (a.0.1 - b.0.1).abs() < ONE_LINE {
        overlap((a.0.0, a.1.0), (b.0.0, b.1.0))
    } else if is_upright(a) && is_upright(b) && (a.0.0 - b.0.0).abs() < ONE_LINE {
        overlap((a.0.1, a.1.1), (b.0.1, b.1.1))
    } else {
        0.0
    }
}

/// How many times the route `points` crosses the legs `lines`: a level leg and an upright one that pass through each other. An end that stands on a leg does not cross it.
pub(super) fn crossings(points: &[P], lines: &[Leg]) -> usize {
    let legs = points.windows(2).filter_map(|leg| Some((*leg.first()?, *leg.get(1)?)));
    legs.map(|leg| lines.iter().filter(|line| cross(leg, **line)).count()).sum()
}

fn cross(a: Leg, b: Leg) -> bool {
    let (level, upright) = if is_level(a) && is_upright(b) {
        (a, b)
    } else if is_upright(a) && is_level(b) {
        (b, a)
    } else {
        return false;
    };
    let inside = |v: f64, from: f64, to: f64| v > from.min(to) + ONE_LINE && v < from.max(to) - ONE_LINE;
    inside(upright.0.0, level.0.0, level.1.0) && inside(level.0.1, upright.0.1, upright.1.1)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/line_end/tests.rs"]
mod tests;
