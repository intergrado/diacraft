//! The distribution of points that a person wrote down: what `share` draws from it, and its mean.

use std::borrow::Cow;

use super::between;
use crate::scenario::Point;

/// What the number `share`, from 0 to under 1, draws from `points`: one of them, or with `line` a value on the straight line between the two whose
/// sums have `share` between them. No points give 0.
pub(super) fn drawn(points: &[Point], line: bool, share: f64) -> f64 {
    let points = ordered(points);
    let total = total(&points);
    let (mut sum, mut before) = (0.0, None);
    for point in points.iter() {
        let from = sum;
        sum += point.share;
        // The shares were added in the same order for `total`, so the last sum is 1 to the last digit, and a point without a share is never drawn.
        let reached = sum / total;
        if line && share <= reached {
            return before.map_or(point.value, |before| between(before, point.value, (share * total - from) / point.share));
        }
        if !line && share < reached {
            return point.value;
        }
        before = Some(point.value);
    }
    before.unwrap_or(0.0)
}

/// The mean of what is drawn from `points`.
pub(crate) fn mean(points: &[Point], line: bool) -> f64 {
    let points = ordered(points);
    let total = total(&points);
    let (mut mean, mut before) = (0.0, None);
    for point in points.iter() {
        let from = before.filter(|_| line).unwrap_or(point.value);
        mean += between(from, point.value, 0.5) * (point.share / total);
        before = Some(point.value);
    }
    mean
}

/// The sum of the shares, in the order of the points.
fn total(points: &[Point]) -> f64 {
    points.iter().map(|point| point.share).sum()
}

/// `points` in order of their values.
fn ordered(points: &[Point]) -> Cow<'_, [Point]> {
    if points.is_sorted_by(|one, next| one.value <= next.value) {
        return Cow::Borrowed(points);
    }
    let mut points = points.to_vec();
    points.sort_by(|one, other| one.value.total_cmp(&other.value));
    Cow::Owned(points)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/random/points/tests.rs"]
mod tests;
