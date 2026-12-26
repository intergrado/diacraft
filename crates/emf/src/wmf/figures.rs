//! The figures of a path as a WMF holds them: polygons flat to a quarter of a unit, cut to the 16 bits of a coordinate, in whole units.
//! What lies past 16 bits is cut off and never moved to the edge, which would bend the sides that lead to it.

use kurbo::{BezPath, PathEl, Point};

use super::units::EDGE;

/// How far a side of a polygon may lie from the curve it stands for, in units.
const FLATNESS: f64 = 0.25;

/// One figure of a path: its points, and whether it closes.
#[derive(Debug, PartialEq)]
pub(super) struct Figure {
    pub(super) points: Vec<Point>,
    pub(super) closed: bool,
}

/// The figures of `path`, its curves flat to [`FLATNESS`], or `None` when they would hold more than `most` points. A point that is no number
/// is left out.
pub(super) fn figures(path: &BezPath, most: usize) -> Option<Vec<Figure>> {
    let mut out: Vec<Figure> = Vec::new();
    let mut start = Point::ZERO;
    let mut points = 0usize;
    kurbo::flatten(path, FLATNESS, |el| {
        points = points.saturating_add(1);
        if points <= most {
            take(&mut out, &mut start, el);
        }
    });
    (points <= most).then_some(out)
}

/// One step of a flattened path, taken into the figures.
fn take(out: &mut Vec<Figure>, start: &mut Point, el: PathEl) {
    match el {
        PathEl::MoveTo(p) => {
            *start = p;
            out.push(Figure { points: Vec::new(), closed: false });
            add(out, p);
        }
        PathEl::LineTo(p) => {
            // A line after a figure closes goes on from where that figure started.
            if out.last().is_some_and(|f| f.closed) {
                out.push(Figure { points: Vec::new(), closed: false });
                add(out, *start);
            }
            add(out, p);
        }
        PathEl::ClosePath => {
            if let Some(f) = out.last_mut() {
                f.closed = true;
            }
        }
        PathEl::QuadTo(..) | PathEl::CurveTo(..) => {}
    }
}

/// Adds `p` to the last figure.
fn add(figures: &mut [Figure], p: Point) {
    if let (Some(f), true) = (figures.last_mut(), p.is_finite()) {
        f.points.push(p);
    }
}

/// The part of the closed polygon `points` within the coordinates a record holds (Sutherland and Hodgman's clipping, one edge at a time).
pub(super) fn cut_polygon(points: &[Point]) -> Vec<Point> {
    let mut ring = points.to_vec();
    if ring.iter().all(|p| within(*p)) {
        return ring;
    }
    // Each edge as the coordinate it limits and the side of zero it lies on.
    for (upright, sign) in [(true, 1.0), (true, -1.0), (false, 1.0), (false, -1.0)] {
        let past = |p: Point| sign * if upright { p.x } else { p.y } - EDGE;
        let mut kept = Vec::with_capacity(ring.len().saturating_add(4));
        let Some(mut before) = ring.last().copied() else { return ring };
        for p in ring {
            let (from, to) = (past(before), past(p));
            if (from > 0.0) != (to > 0.0) {
                let mut met = before.lerp(p, from / (from - to));
                if upright {
                    met.x = sign * EDGE;
                } else {
                    met.y = sign * EDGE;
                }
                kept.push(met);
            }
            if to <= 0.0 {
                kept.push(p);
            }
            before = p;
        }
        ring = kept;
    }
    ring
}

/// The pieces of the open line `points` within the coordinates a record holds (Liang and Barsky's clipping of each side).
pub(super) fn cut_line(points: &[Point]) -> Vec<Vec<Point>> {
    if points.iter().all(|p| within(*p)) {
        return vec![points.to_vec()];
    }
    let mut out: Vec<Vec<Point>> = Vec::new();
    let mut open = false;
    for [a, b] in points.array_windows::<2>() {
        let Some((from, to)) = span(*a, *b) else {
            open = false;
            continue;
        };
        if !open || from > 0.0 {
            out.push(vec![a.lerp(*b, from)]);
        }
        if let Some(piece) = out.last_mut() {
            piece.push(a.lerp(*b, to));
        }
        // The next side goes on with this piece only when this one ends inside.
        open = to >= 1.0;
    }
    out
}

/// The share of the way from `a` to `b` where the side lies within the coordinates a record holds, or `None` when none of it does.
fn span(a: Point, b: Point) -> Option<(f64, f64)> {
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for (start, step) in [(a.x, b.x - a.x), (a.y, b.y - a.y)] {
        for (at, way) in [(start, step), (-start, -step)] {
            // The share of the way at which this edge is met.
            let room = EDGE - at;
            if way == 0.0 {
                if room < 0.0 {
                    return None;
                }
            } else if way > 0.0 {
                to = to.min(room / way);
            } else {
                from = from.max(room / way);
            }
        }
    }
    (from <= to).then_some((from, to))
}

/// Whether a record holds both coordinates of `p`.
pub(super) fn within(p: Point) -> bool {
    p.x.abs() <= EDGE && p.y.abs() <= EDGE
}

/// `points`, already cut, in whole units, a point like the one before it dropped.
#[expect(clippy::cast_possible_truncation, reason = "each coordinate is clamped to the range of an i16 first")]
pub(super) fn whole(points: &[Point]) -> Vec<[i16; 2]> {
    let unit = |v: f64| v.round().clamp(-EDGE, EDGE) as i16;
    let mut out: Vec<[i16; 2]> = Vec::with_capacity(points.len());
    for p in points {
        let q = [unit(p.x), unit(p.y)];
        if out.last() != Some(&q) {
            out.push(q);
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/emf/src/wmf/figures/tests.rs"]
mod tests;
