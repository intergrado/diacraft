//! The bends of a route through its waypoints by legs level and upright by turns (S-R58 point 4): `segmentEdgeStyle`, `orthogonalEdgeStyle`
//! with waypoints, and two fixed or free ends too near for the jetties.
//!
//! Adapted from draw.io's `mxEdgeStyle.SegmentConnector` (`src/main/webapp/mxgraph/src/view/mxEdgeStyle.js`, commit `2b09b3e228467cb4b74c2318ad364d5542ec76fb`, Apache License
//! 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd and draw.io AG): see `NOTICE` and `docs/provenance.md`.

use super::Terminal;
use super::tenth::{tenth_point, tenth_rect};
use crate::read::geom::{Pt, Rect};

/// How near a waypoint is to be to an end's point to be taken as level or upright with it, and how far apart two bends are to be to be two, in px.
const TOLERANCE: f64 = 1.0;

/// One end as the router has it.
struct End {
    /// The fixed or free point, rounded.
    point: Option<Pt>,
    /// The same as the file says it.
    raw: Option<Pt>,
    /// The box of a floating end's shape, which the route keeps its bends out of.
    channel: Option<Rect>,
    /// The routing centre of a floating end.
    centre: Pt,
}

impl End {
    fn of(end: &Terminal) -> End {
        let raw = (!end.floating).then_some(end.at);
        let channel = end.shape.filter(|_| end.floating).map(|shape| tenth_rect(shape.rect));
        End { point: raw.map(tenth_point), raw, channel, centre: end.routing_centre() }
    }

    /// Where its leg is counted from.
    fn at(&self) -> Pt {
        self.point.unwrap_or(self.centre)
    }

    /// Whether a leg level at `y` misses the end.
    fn misses_y(&self, y: f64) -> bool {
        self.point.map_or_else(|| self.channel.is_some_and(|b| !b.holds_y(y)), |p| p.y != y)
    }

    /// Whether a leg upright at `x` misses the end.
    fn misses_x(&self, x: f64) -> bool {
        self.point.map_or_else(|| self.channel.is_some_and(|b| !b.holds_x(x)), |p| p.x != x)
    }
}

/// The bends between `source` and `target` through `waypoints`. With `keep`, a last waypoint on the last leg stays a bend where it says which way that leg runs, though draw.io
/// has no point there: a save writes the bends as the waypoints, and without it would write one too few.
pub(super) fn bends(source: &Terminal, target: &Terminal, waypoints: &[Pt], keep: bool) -> Vec<Pt> {
    let ends = [End::of(source), End::of(target)];
    let [from, to] = &ends;
    let mut turns = turns(&ends, waypoints, keep);
    // Bends within the shape of a floating end are left out from that end on.
    if let Some(channel) = from.channel {
        let first = turns.iter().position(|p| !channel.holds(*p)).unwrap_or(turns.len());
        turns.drain(..first);
    }
    if let Some(channel) = to.channel {
        let keep = turns.iter().rposition(|p| !channel.holds(*p)).map_or(0, |last| last.saturating_add(1));
        turns.truncate(keep);
    }
    let mut bends: Vec<Pt> = Vec::with_capacity(turns.len());
    let mut previous = from.raw;
    for turn in turns.into_iter().map(tenth_point) {
        if previous.is_none_or(|p| (p.x - turn.x).abs() >= TOLERANCE || (p.y - turn.y).abs() >= TOLERANCE) {
            bends.push(turn);
            previous = Some(turn);
        }
    }
    // A last bend at the target's own point is left out, and the one before it goes in line with that point.
    if let Some(end) = to.point.filter(|_| !waypoints.is_empty())
        && bends.last().is_some_and(|p| (end.x - p.x).abs() <= TOLERANCE && (end.y - p.y).abs() <= TOLERANCE)
    {
        bends.pop();
        if let Some(before) = bends.last_mut() {
            snap(before, end);
        }
    }
    bends
}

/// The turns of the legs, level and upright by turns, before those that do nothing are left out.
fn turns([from, to]: &[End; 2], waypoints: &[Pt], keep: bool) -> Vec<Pt> {
    let mut way = waypoints.to_vec();
    if let Some(first) = way.first_mut() {
        snap(first, from.at());
    }
    if let Some((last, point)) = way.last_mut().zip(to.point) {
        snap(last, point);
    }
    let mut turns = Vec::with_capacity(way.len().saturating_add(2));
    let mut pen = from.at();
    let (mut at, level) = match way.first().copied() {
        Some(first) => {
            let level = level_first([from, to], &mut way);
            if level && from.misses_y(first.y) {
                turns.push(Pt { x: pen.x, y: first.y });
            } else if !level && from.misses_x(first.x) {
                turns.push(Pt { x: first.x, y: pen.y });
            }
            put(&mut pen, first, level);
            (first, level)
        }
        None => (pen, true),
    };
    let mut level = level;
    // Whether the last waypoint moved no leg, and so only says which way the next one runs.
    let mut still = false;
    if !waypoints.is_empty() {
        let several = way.len() >= 2;
        for next in way {
            level = !level;
            at = next;
            let before = pen;
            put(&mut pen, next, level);
            turns.push(pen);
            still = several && pen == before;
        }
    }
    let end = to.at();
    if keep && still && to.point.is_none() {
        let (from_pen, onward) = if level { (at.x - pen.x, end.x - at.x) } else { (at.y - pen.y, end.y - at.y) };
        if from_pen.abs() >= TOLERANCE && from_pen * onward > 0.0 {
            turns.push(at);
        }
    }
    if level && to.misses_y(at.y) {
        turns.push(Pt { x: end.x, y: at.y });
    } else if !level && to.misses_x(at.x) {
        turns.push(Pt { x: at.x, y: end.y });
    }
    turns
}

/// Whether the first leg runs level: as the first waypoint lies to the source, and when that does not say, as the last lies to the target. A waypoint at the very point of an end
/// is taken out.
fn level_first(ends: [&End; 2], way: &mut Vec<Pt>) -> bool {
    let Some(mut current) = way.first().copied() else { return true };
    for (index, end) in ends.into_iter().enumerate() {
        let same_x = end.point.is_some_and(|p| p.x == current.x);
        let same_y = end.point.is_some_and(|p| p.y == current.y);
        let level = same_y || end.channel.is_some_and(|b| b.holds_y(current.y));
        let upright = same_x || end.channel.is_some_and(|b| b.holds_x(current.x));
        let unsaid = index == 0 && ((level && upright) || (same_x && same_y));
        if !unsaid && (level || upright) {
            // From the target's end the legs are counted back.
            return if index == 1 && !way.len().is_multiple_of(2) { upright } else { level };
        }
        current = way.last().copied().unwrap_or(current);
        if same_x && same_y && !way.is_empty() {
            way.remove(0);
        }
    }
    true
}

/// Moves the pen along the leg that runs level or upright to the place of `waypoint`.
fn put(pen: &mut Pt, waypoint: Pt, level: bool) {
    if level {
        pen.y = waypoint.y;
    } else {
        pen.x = waypoint.x;
    }
}

/// Puts `p` in line with `to` on each axis where they are less than [`TOLERANCE`] apart.
fn snap(p: &mut Pt, to: Pt) {
    if (p.x - to.x).abs() < TOLERANCE {
        p.x = to.x;
    }
    if (p.y - to.y).abs() < TOLERANCE {
        p.y = to.y;
    }
}
