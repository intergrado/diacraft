//! The line that a `draw:line-skew` says with no path beside it: LibreOffice's own route with its free legs moved.

use super::own_route::OwnRoute;
use super::{IN_LINE, MOST, Place, held, stand};
use crate::read::values::units;
use crate::write::caller_answers::RouteEnd;
use crate::write::splice::shapes::route::HUNDREDTHS_PER_INCH;

/// The most lengths of a skew that move a leg.
const MOST_LEGS: usize = 3;

/// The corners, from the start, of a `standard` connector whose element holds the skew `said` and no path. `height` is the page's, and `per_inch` says how many lengths of the drawing an inch of the
/// paper is; the line runs from the first place of `between` to the second, and its ends stand on `ends`, which it names by the glue points `named` (`None` for the whole of a shape). The places
/// given and got are in the lengths of the drawing, y up, as the file is read; those in `ends` are on the paper. `None` for a skew that does not read, and where the route it moves is not known.
pub fn skewed_route(
    said: &str,
    (height, per_inch): (f64, f64),
    between: [Place; 2],
    ends: &[RouteEnd; 2],
    named: [Option<u32>; 2],
) -> Option<Vec<Place>> {
    if !(per_inch.is_finite() && per_inch > 0.0) {
        return None;
    }
    let to_paper = HUNDREDTHS_PER_INCH / per_inch;
    let values = lengths(said, per_inch)?;
    let on_page = |at: Place| held((at.0 * to_paper, (height - at.1) * to_paper));
    let ([from, to], [start, end]) = (between, ends);
    let start = stand((start, named[0]), height / per_inch, on_page(from)?)?;
    let end = stand((end, named[1]), height / per_inch, on_page(to)?)?;
    let moved = OwnRoute::between(&start, &end, 0.0)?.moved(&values);
    let corners = moved.corners.iter().map(|at| (at.0 / to_paper, height - at.1 / to_paper)).collect();
    Some(drawn(onto_the_ends(corners, moved.is_upright, between), IN_LINE / to_paper))
}

/// The lengths of a skew, in hundredths of a millimetre on the paper. A number with no unit is so many of them. `None` for a text with a part that is no length.
fn lengths(said: &str, per_inch: f64) -> Option<Vec<f64>> {
    let one = |part: &str| {
        let length = units::length(part).map(|length| length.inches / per_inch * HUNDREDTHS_PER_INCH);
        length.or_else(|| units::number_any(part)).map(f64::round).filter(|v| v.abs() <= MOST)
    };
    said.split_ascii_whitespace().take(MOST_LEGS).map(one).collect()
}

/// `corners` with its ends at the two places of `between`, from which they are a rounding away, and the first and the last leg still upright or level.
fn onto_the_ends(mut corners: Vec<Place>, is_upright: bool, [from, to]: [Place; 2]) -> Vec<Place> {
    let legs = corners.len().saturating_sub(1);
    if legs > 1 {
        let ends_upright = is_upright == (legs % 2 == 1);
        for (at, end, is_upright) in [(1, from, is_upright), (legs.saturating_sub(1), to, ends_upright)] {
            match corners.get_mut(at) {
                Some(corner) if is_upright => corner.0 = end.0,
                Some(corner) => corner.1 = end.1,
                None => {}
            }
        }
    }
    if let [first, .., last] = corners.as_mut_slice() {
        (*first, *last) = (from, to);
    }
    corners
}

/// `corners` with none twice and none in the middle of a straight run; the ends stay. Two places nearer to each other than `near` are one.
fn drawn(corners: Vec<Place>, near: f64) -> Vec<Place> {
    let is_one = |a: f64, b: f64| (a - b).abs() <= near;
    let goes_on = |a: Place, b: Place, c: Place| {
        let (upright, level) = (is_one(a.0, b.0) && is_one(b.0, c.0), is_one(a.1, b.1) && is_one(b.1, c.1));
        (upright && (b.1 - a.1) * (c.1 - b.1) >= 0.0) || (level && (b.0 - a.0) * (c.0 - b.0) >= 0.0)
    };
    let mut out: Vec<Place> = Vec::with_capacity(corners.len());
    let last = corners.len().saturating_sub(1);
    for (i, at) in corners.into_iter().enumerate() {
        let is_there = |on: &Place| is_one(on.0, at.0) && is_one(on.1, at.1);
        if out.last().is_some_and(is_there) {
            if i < last || out.len() < 2 {
                continue;
            }
            // The end is where the connector ends to its last digit.
            out.pop();
        }
        while let [.., a, b] = out.as_slice()
            && goes_on(*a, *b, at)
        {
            out.pop();
        }
        out.push(at);
    }
    out
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/odg/src/write/splice/shapes/route/skew/skewed/tests.rs"]
mod tests;
