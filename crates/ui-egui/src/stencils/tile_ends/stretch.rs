//! A stretch of a line from one corner to the next, and the cutting of a line at its corners.

use egui::Pos2;

/// The turn that ends one stretch of a line and begins the next, in radians: some forty degrees, more than the steps of a curve turn.
const CORNER: f32 = 0.7;
/// The shortest step of a line that has a direction, in points.
const STEP: f32 = 0.01;

/// A stretch of a line from one corner to the next.
pub(super) struct Stretch {
    pub(super) points: Vec<Pos2>,
    /// It is a closed curve that has no corner.
    pub(super) is_ring: bool,
    /// Whether it begins and whether it ends at a corner of the line, and not at an end of it.
    pub(super) corners: (bool, bool),
}

/// How long a line is.
pub(super) fn length(points: &[Pos2]) -> f32 {
    points.iter().zip(points.iter().skip(1)).map(|(a, b)| a.distance(*b)).sum()
}

/// `line` cut at its corners, and whether it is closed. A closed line is cut at its corners alone, and not where it begins.
pub(super) fn stretches(line: &[Pos2]) -> (Vec<Stretch>, bool) {
    let mut points: Vec<Pos2> = Vec::with_capacity(line.len());
    for p in line {
        if points.last().is_none_or(|last| last.distance(*p) > STEP) {
            points.push(*p);
        }
    }
    let is_closed = points.len() > 3 && points.first().zip(points.last()).is_some_and(|(a, b)| a.distance(*b) <= STEP);
    if is_closed {
        points.pop();
    }
    let count = points.len();
    if count < 2 {
        return (vec![Stretch { points, is_ring: false, corners: (false, false) }], false);
    }
    let point = |at: usize| points.get(at % count).copied().unwrap_or_default();
    let is_corner = |at: usize| {
        let (before, after) = (point(at) - point(at + count - 1), point(at + 1) - point(at));
        (before.x * after.y - before.y * after.x).atan2(before.dot(after)).abs() > CORNER
    };
    let mut corners: Vec<usize> = (0..count).filter(|at| (is_closed || (*at > 0 && at + 1 < count)) && is_corner(*at)).collect();
    if is_closed {
        let Some(first) = corners.first().copied() else {
            return (vec![Stretch { points: (0..=count).map(point).collect(), is_ring: true, corners: (false, false) }], true);
        };
        corners.push(first + count);
    } else {
        corners.insert(0, 0);
        corners.push(count - 1);
    }
    let ends = corners.iter().zip(corners.iter().skip(1));
    let is_turn = |at: usize| is_closed || (at > 0 && at + 1 < count);
    let stretch = |(from, to): (&usize, &usize)| Stretch {
        points: (*from..=*to).map(point).collect(),
        is_ring: false,
        corners: (is_turn(*from), is_turn(*to)),
    };
    (ends.map(stretch).collect(), is_closed)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/tile_ends/stretch/tests.rs"]
mod tests;
