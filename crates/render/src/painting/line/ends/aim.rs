//! The way a mark points on a line that ends in a curve, and where that line is cut.
//!
//! On a curved last row a mark points from its tip to the point of the line that lies as far from the tip, in a straight line, as the stop of
//! its number is, and the line is cut by the same measure, so that it enters the mark on its axis. Where the curve is shorter than the stop,
//! the mark points to where that curve begins: at the last corner, or at the end of the last straight row.

use kurbo::{CubicBez, ParamCurve, ParamCurveArclen, PathSeg, Point, Vec2};

use super::NO_LENGTH;
use super::stretch::{JOG, Stretch, corner_at};

/// How many points of a piece are tried for its first one as far from the tip as asked.
const SAMPLES: u32 = 16;

/// How often the way between two tried points is halved to find that one.
const HALVINGS: u32 = 48;

/// The accuracy of a length along a piece, in paper inches, the same that the cuts and the corners are measured with.
const ACCURACY: f64 = 1.0e-6;

/// What a curved end says about its mark.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Aim {
    /// The way from the tip back into the line, of length 1.
    pub(super) back: Vec2,
    /// How much of the line, measured along it, is cut off under the mark, before each end looks at its own part ([`super::stretch::cut_of_the_part`]).
    pub(super) cut: f64,
}

/// The aim of the mark at one end of `line` (`from_start`: at its start). `stop` is the stop of the mark's number and `cut` how far the line
/// begins from the tip, both in paper inches and measured in a straight line.
///
/// `None` where the mark keeps the tangent and the line is cut along its length: a mark whose stop is at the vertex, and a last row that is a
/// straight line, however short it is.
pub(super) fn aim(line: &[Stretch], from_start: bool, stop: f64, cut: f64) -> Option<Aim> {
    if stop <= 0.0 {
        return None;
    }
    let mut pieces = (0..line.len())
        .map(|step| if from_start { step } else { line.len() - 1 - step })
        .filter_map(|at| line.get(at))
        .map(|stretch| outward(stretch.seg, from_start))
        .inspect(|_| crate::tally::aim_piece())
        .filter(|(piece, _)| has_length(piece))
        .peekable();
    let &(first, straight) = pieces.peek()?;
    if straight {
        return None;
    }
    let tip = first.p0;
    let corner = corner_at(line, from_start, f64::INFINITY);
    let (mut walked, mut curve_end) = (0.0, tip);
    let (mut point, mut length) = (None, None);
    for (piece, straight) in pieces {
        let past_the_curve = straight && piece.p0.distance(piece.p3) > JOG || corner.is_some_and(|at| walked >= at - ACCURACY);
        if point.is_none() && past_the_curve {
            point = Some(curve_end);
        }
        if length.is_none() {
            length = first_at(&piece, tip, cut).map(|t| walked + piece.subsegment(0.0..t).arclen(ACCURACY));
        }
        if point.is_none() {
            point = first_at(&piece, tip, stop).map(|t| piece.eval(t));
        }
        if point.is_some() && length.is_some() {
            break;
        }
        walked += piece.arclen(ACCURACY);
        curve_end = piece.p3;
    }
    let back = point.unwrap_or(curve_end) - tip;
    let far = back.hypot();
    // A line that is nowhere that far from its tip gives its whole length as the cut, and that cuts nothing.
    (far > NO_LENGTH).then(|| Aim { back: back / far, cut: length.unwrap_or(walked) })
}

/// A segment as a cubic that runs from the end of the line inward, and whether it is a straight one.
fn outward(seg: PathSeg, from_start: bool) -> (CubicBez, bool) {
    let cubic = match seg {
        PathSeg::Line(l) => CubicBez::new(l.p0, l.p0.lerp(l.p1, 1.0 / 3.0), l.p0.lerp(l.p1, 2.0 / 3.0), l.p1),
        PathSeg::Quad(q) => q.raise(),
        PathSeg::Cubic(c) => c,
    };
    let turned = if from_start { cubic } else { CubicBez::new(cubic.p3, cubic.p2, cubic.p1, cubic.p0) };
    (turned, matches!(seg, PathSeg::Line(_)))
}

/// Whether a piece goes anywhere: a segment that is a point has no row of its own to say.
fn has_length(piece: &CubicBez) -> bool {
    [piece.p1, piece.p2, piece.p3].iter().any(|p| p.distance(piece.p0) > NO_LENGTH)
}

/// Where on `piece`, as its parameter, the first point lies that is `distance` from `tip` or farther; `None` when none of its points is.
fn first_at(piece: &CubicBez, tip: Point, distance: f64) -> Option<f64> {
    // A curve lies within the hull of its points: with all of them nearer than `distance`, so is all of it.
    if [piece.p0, piece.p1, piece.p2, piece.p3].iter().all(|p| p.distance(tip) < distance) {
        return None;
    }
    let far = |t: f64| piece.eval(t).distance(tip) >= distance;
    let step = 1.0 / f64::from(SAMPLES);
    let high = (1..=SAMPLES).map(|k| f64::from(k) * step).find(|t| far(*t))?;
    let (mut low, mut high) = (high - step, high);
    for _ in 0..HALVINGS {
        let middle = 0.5 * (low + high);
        if far(middle) {
            high = middle;
        } else {
            low = middle;
        }
    }
    Some(high)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/line/ends/aim/tests.rs"]
mod tests;
