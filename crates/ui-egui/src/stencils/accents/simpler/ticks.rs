//! The ticks that count the wires of a line, which stand so close together on a tile that they are one blot.

use super::super::super::Figure;
use super::{of_lines, point_of};
use crate::edit::geom::{P, distance};

/// How far apart the middles of two ticks are drawn at least, in points of the tile, for them to be counted, and how long one that stands alone is.
const APART: f64 = 3.6;
const LONG_ENOUGH: f64 = 6.0;
/// The most of these points two ticks stand apart where they are drawn larger, and the longest such a tick is.
const CLOSE: f64 = 2.4;
const SHORT: f64 = 2.6;
/// The least share of the figure's longer side that the line itself takes.
const LONG: f64 = 0.8;
/// How far two ticks, or two steps from one to the next, may differ and still be alike, in points of the tile.
const ALIKE: f64 = 0.15;

/// A line with small ticks across its middle, alike and as far apart as each other, and nothing else: the ticks larger about the middle of them all, so that they stand [`APART`].
pub(super) fn larger(figure: &Figure) -> Option<Figure> {
    let [line, ticks @ ..] = figure.lines.as_slice() else { return None };
    let point = point_of(figure);
    let ends = |line: &Vec<P>| if let [a, b] = line.as_slice() { Some((*a, *b)) } else { None };
    let (from, to) = ends(line)?;
    if !figure.areas.is_empty() || distance(from, to) < LONG {
        return None;
    }
    let ticks: Vec<(P, P)> = ticks.iter().map(ends).collect::<Option<_>>()?;
    let (first, last) = (ticks.first()?, ticks.last()?);
    let centre = midway(middle(first), middle(last));
    let is_central = distance(centre, midway(from, to)) <= ALIKE * point;
    if !is_central || distance(first.0, first.1) > SHORT * point {
        return None;
    }
    let times = growth(&ticks, point)?;
    let grown = |p: P| (centre.0 + (p.0 - centre.0) * times, centre.1 + (p.1 - centre.1) * times);
    let mut lines = vec![vec![from, to]];
    lines.extend(ticks.iter().map(|(a, b)| vec![grown(*a), grown(*b)]));
    of_lines(lines)
}

/// How many times larger `ticks` are drawn, where `point` is a point of the tile; `None` where they are not alike, not evenly apart, or can be counted as they are.
fn growth(ticks: &[(P, P)], point: f64) -> Option<f64> {
    let first = ticks.first()?;
    let Some(second) = ticks.get(1) else { return Some(LONG_ENOUGH * point / distance(first.0, first.1)).filter(|times| times.is_finite()) };
    let way = |(a, b): &(P, P)| (b.0 - a.0, b.1 - a.1);
    let step = |a: &(P, P), b: &(P, P)| way(&(middle(a), middle(b)));
    let alike = |a: P, b: P| distance(a, b) <= ALIKE * point;
    let is_even = ticks.iter().all(|tick| alike(way(tick), way(first)))
        && ticks.iter().zip(ticks.iter().skip(1)).all(|(a, b)| alike(step(a, b), step(first, second)));
    let apart = distance(middle(first), middle(second));
    (is_even && apart > 0.0 && apart <= CLOSE * point).then_some(APART * point / apart)
}

/// The middle of a tick.
fn middle((a, b): &(P, P)) -> P {
    midway(*a, *b)
}

/// The place halfway from `a` to `b`.
fn midway(a: P, b: P) -> P {
    ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
}
