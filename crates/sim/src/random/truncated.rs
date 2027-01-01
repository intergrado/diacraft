//! Values of the normal distribution between two limits, not values pushed to the edge.

use libm::exp;

use super::stream::Stream;
use super::{between, kept, normal, wait};

/// Limits that lie more deviations than this to one side of the mean leave nothing but the nearer of the two.
const FAR: f64 = 1e6;

/// Limits around the mean, up to this many deviations apart, are filled better by even draws than by normal ones.
const NARROW: f64 = 2.5;

/// A value between `min` and `max` of the normal distribution with `mean` and `deviation`.
pub(super) fn drawn(stream: &mut Stream, mean: f64, deviation: f64, min: f64, max: f64) -> f64 {
    let held = |value: f64| value.max(min).min(max);
    let (low, high) = ((min - mean) / deviation, (max - mean) / deviation);
    if deviation <= 0.0 || low > FAR || high < -FAR {
        return held(mean);
    }
    let drawn = if low > 0.0 {
        tail(stream, low, high)
    } else if high < 0.0 {
        -tail(stream, -high, -low)
    } else {
        middle(stream, low, high)
    };
    held(mean + deviation * drawn)
}

/// A value between `low` and `high`, which have 0 between them.
fn middle(stream: &mut Stream, low: f64, high: f64) -> f64 {
    if high - low > NARROW {
        return kept(0.0, || normal::tried(stream).filter(|value| (low..=high).contains(value)));
    }
    kept(0.0, || {
        let value = between(low, high, stream.share());
        (stream.share() < exp(-value * value / 2.0)).then_some(value)
    })
}

/// A value between `low` and `high`, both above 0: the exponential proposal of the tail with its best rate, or even draws where the limits lie
/// closer together than one step of that proposal.
fn tail(stream: &mut Stream, low: f64, high: f64) -> f64 {
    let rate = (low + (low * low + 4.0).sqrt()) / 2.0;
    if high - low < 1.0 / rate {
        return kept(low, || {
            let value = between(low, high, stream.share());
            (stream.share() < exp((low - value) * (low + value) / 2.0)).then_some(value)
        });
    }
    kept(low, || {
        let value = low + wait(stream) / rate;
        let past = value - rate;
        (value <= high && stream.share() < exp(-past * past / 2.0)).then_some(value)
    })
}
