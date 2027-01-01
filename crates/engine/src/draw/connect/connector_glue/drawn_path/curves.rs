//! The curves of a path that is no route, as the outline draws them: a place on the path and how far along it is are measured on them, and not on the straight pieces they are flattened into.

use kurbo::{BezPath, ParamCurve, ParamCurveArclen, ParamCurveNearest, PathSeg, Point};

use crate::draw::route::P;

/// How close, in drawing units, a place and a length along a curve are found: far below what moves a row that an end is glued to.
const ACCURACY: f64 = 1.0e-12;

/// The same as a share of the largest coordinate, for a path far from the origin or large: no number there is known better, and kurbo would cut a curve without end to find it.
const SHARE_OF_SIZE: f64 = 1.0e-13;

/// The largest coordinate, in drawing units, of a path whose curves are measured. A path farther out keeps its straight pieces: a file can hold any number, and the arithmetic of curves does not end there.
const MOST_COORDINATE: f64 = 1.0e9;

/// The segments of a path in order, each with how far along the path it begins.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Curves {
    segments: Vec<(PathSeg, f64)>,
    length: f64,
    accuracy: f64,
}

impl Curves {
    /// The segments of `paths`, in drawing units. `None` when there is none, when a coordinate is not a number or is past [`MOST_COORDINATE`], and when their length is not a number.
    pub(super) fn of(paths: &[BezPath]) -> Option<Curves> {
        let accuracy = accuracy_of(paths)?;
        let mut segments = Vec::new();
        let mut length = 0.0_f64;
        for segment in paths.iter().flat_map(BezPath::segments) {
            segments.push((segment, length));
            length += segment.arclen(accuracy);
        }
        (!segments.is_empty() && length.is_finite()).then_some(Curves { segments, length, accuracy })
    }

    /// How long the path is.
    pub(super) fn length(&self) -> f64 {
        self.length
    }

    /// How many pieces the path is walked in.
    pub(super) fn count(&self) -> usize {
        self.segments.len()
    }

    /// The place on the path nearest `p`, how far along the path it is, and the piece it is on: the first of equals.
    pub(super) fn nearest(&self, p: P) -> Option<(P, f64, usize)> {
        let to = Point::new(p.0, p.1);
        let mut best: Option<(f64, PathSeg, f64, f64, usize)> = None;
        for (piece, &(segment, start)) in self.segments.iter().enumerate() {
            let near = segment.nearest(to, self.accuracy);
            if best.is_none_or(|(least, ..)| near.distance_sq < least) {
                best = Some((near.distance_sq, segment, near.t, start, piece));
            }
        }
        best.map(|(_, segment, t, start, piece)| {
            let place = segment.eval(t);
            ((place.x, place.y), start + segment.subsegment(0.0..t).arclen(self.accuracy), piece)
        })
    }

    /// The place `along` the path from its begin (held between 0 and its length); where it falls on a gap, the end of the piece `piece` when one is given.
    pub(super) fn at(&self, along: f64, piece: impl Into<Option<usize>>) -> Option<P> {
        let along = if along.is_finite() { along.clamp(0.0, self.length) } else { 0.0 };
        let piece: Option<usize> = piece.into();
        if let Some(want) = piece
            && let Some(&(segment, start)) = self.segments.get(want)
        {
            let end = self.segments.get(want.saturating_add(1)).map_or(self.length, |&(_, next)| next);
            if along >= start - self.accuracy && along <= end + self.accuracy {
                let local = (along - start).clamp(0.0, end - start);
                let place = segment.eval(segment.inv_arclen(local, self.accuracy));
                return Some((place.x, place.y));
            }
        }
        let at = self.segments.partition_point(|(_, start)| *start <= along).checked_sub(1)?;
        let &(segment, start) = self.segments.get(at)?;
        let place = segment.eval(segment.inv_arclen(along - start, self.accuracy));
        Some((place.x, place.y))
    }
}

/// How close a place on `paths` is found; `None` when a coordinate of theirs is not a number or is past [`MOST_COORDINATE`].
fn accuracy_of(paths: &[BezPath]) -> Option<f64> {
    let mut largest = 0.0_f64;
    for path in paths {
        // (A box drops a number that is not one, so the path is asked first.)
        if !path.is_finite() {
            return None;
        }
        let bounds = path.control_box();
        for coordinate in [bounds.x0, bounds.y0, bounds.x1, bounds.y1] {
            if !(-MOST_COORDINATE..=MOST_COORDINATE).contains(&coordinate) {
                return None;
            }
            largest = largest.max(coordinate.abs());
        }
    }
    Some(ACCURACY.max(largest * SHARE_OF_SIZE))
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/connect/connector_glue/drawn_path/curves/tests.rs"]
mod tests;
