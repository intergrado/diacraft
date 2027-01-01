//! The vertices of an outline and the way the path runs at each one, for the marks set there (SVG 2, "Path directionality").

use std::f64::consts::{PI, TAU};

use kurbo::{BezPath, PathEl, Point, Vec2};

/// A vertex of an outline: where it is, and the way the path comes into it and goes out of it.
pub(super) struct Vertex {
    pub at: Point,
    incoming: Option<Vec2>,
    outgoing: Option<Vec2>,
}

/// A segment as one command of the path data drew it: the ways at its two ends are `None` when it has no length.
struct Segment {
    to: Point,
    start: Option<Vec2>,
    end: Option<Vec2>,
}

/// A subpath being put together.
struct Figure {
    start: Point,
    /// Whether its start is a vertex of the path data, and not the point a `Z` came back to.
    marked: bool,
    closed: bool,
    segments: Vec<Segment>,
}

impl Vertex {
    /// The direction a mark with `orient="auto"` points here, in radians: half way between the way in and the way out where
    /// there are both, else the one there is, else along x.
    pub(super) fn direction(&self) -> f64 {
        match (self.incoming, self.outgoing) {
            (Some(into), Some(out)) => {
                let (mut a, b) = (into.atan2(), out.atan2());
                if (a - b).abs() > PI {
                    a += TAU;
                }
                f64::midpoint(a, b)
            }
            (Some(only), None) | (None, Some(only)) => only.atan2(),
            (None, None) => 0.0,
        }
    }
}

/// The vertices of `path` in the order of its data. `unmarked` holds, in order, the elements whose end is no vertex: a piece of an arc
/// before its last, and the move that begins a figure after a `Z` with no `M` of its own.
pub(super) fn vertices(path: &BezPath, unmarked: &[usize]) -> Vec<Vertex> {
    let mut out = Vec::new();
    let mut figure: Option<Figure> = None;
    let mut joined = false;
    for (i, element) in path.elements().iter().enumerate() {
        let marked = unmarked.binary_search(&i).is_err();
        if let PathEl::MoveTo(start) = *element {
            finish(figure.take(), &mut out);
            figure = Some(Figure { start, marked, closed: false, segments: Vec::new() });
            joined = false;
            continue;
        }
        let Some(figure) = figure.as_mut() else { continue };
        draw(figure, *element, joined);
        joined = !marked;
    }
    finish(figure, &mut out);
    out
}

/// Adds the segment of a drawing element to `figure`; `joined` to the last one, as a further piece of the same command.
fn draw(figure: &mut Figure, element: PathEl, joined: bool) {
    let from = figure.segments.last().map_or(figure.start, |s| s.to);
    let (points, count) = match element {
        PathEl::LineTo(p) => ([p; 3], 1),
        PathEl::QuadTo(a, p) => ([a, p, p], 2),
        PathEl::CurveTo(a, b, p) => ([a, b, p], 3),
        PathEl::ClosePath => {
            figure.closed = true;
            ([figure.start; 3], 1)
        }
        PathEl::MoveTo(_) => return,
    };
    let points = points.get(..count).unwrap_or_default();
    let to = points.last().copied().unwrap_or(from);
    let way = |a: Point, b: Point| Some(b - a).filter(|d| d.hypot() > 1.0e-9).map(Vec2::normalize);
    // The way out of the start is toward the first point that is not on it; the way into the end, from the last that is not on it.
    let start = points.iter().find_map(|p| way(from, *p));
    let end = points.iter().rev().skip(1).chain(std::iter::once(&from)).find_map(|p| way(*p, to));
    match figure.segments.last_mut() {
        Some(last) if joined => {
            last.to = to;
            last.start = last.start.or(start);
            last.end = end.or(last.end);
        }
        _ => figure.segments.push(Segment { to, start, end }),
    }
}

/// The vertices of `figure`, after the segments of no length have taken their neighbours' directions.
fn finish(figure: Option<Figure>, out: &mut Vec<Vertex>) {
    let Some(mut figure) = figure else { return };
    neighbours(&mut figure.segments);
    let first = figure.segments.first().and_then(|s| s.start);
    let last = figure.segments.last().and_then(|s| s.end);
    if figure.marked {
        out.push(Vertex { at: figure.start, incoming: figure.closed.then_some(last).flatten(), outgoing: first });
    }
    for (i, segment) in figure.segments.iter().enumerate() {
        let outgoing = figure.segments.get(i + 1).map_or_else(|| figure.closed.then_some(first).flatten(), |next| next.start);
        out.push(Vertex { at: segment.to, incoming: segment.end, outgoing });
    }
}

/// Gives each segment of no length the direction of its neighbour: the way in from the one before, the way out to the one after, and
/// the x axis in a figure with no length at all.
fn neighbours(segments: &mut [Segment]) {
    let mut before = Vec::with_capacity(segments.len());
    let mut known = None;
    for segment in segments.iter() {
        before.push(known);
        known = segment.end.or(known);
    }
    let mut known = None;
    for (segment, before) in segments.iter_mut().zip(before).rev() {
        let after = known;
        known = segment.start.or(known);
        if segment.start.is_none() && segment.end.is_none() {
            segment.start = before.or(after);
            segment.end = after.or(before);
        }
        segment.start = segment.start.or(Some(Vec2::new(1.0, 0.0)));
        segment.end = segment.end.or(Some(Vec2::new(1.0, 0.0)));
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/svg/src/read/vertex/tests.rs"]
mod tests;
