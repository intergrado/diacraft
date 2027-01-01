//! Whole numbers: the binomial and the Poisson distribution. They are counted as floats, which are exact up to 2^53.

use libm::exp;

use super::stream::Stream;
use super::{TRIES, gamma};
use crate::limits::MAX_TRIALS;

/// So many trials or fewer are made one by one.
const SINGLES: u32 = 30;

/// Up to this mean, arrivals are counted one by one.
const SHORT: f64 = 10.0;

/// How many of `trials` trials, a whole number, succeed when each does with `chance`.
///
/// The trials stand for even draws, of which those up to `chance` succeed. The place of the middle one in order of size follows a beta
/// distribution. It settles one half of the trials, and the other half is what is left.
pub(super) fn binomial(stream: &mut Stream, trials: f64, chance: f64) -> f64 {
    let (mut left, mut chance, mut successes) = (trials.min(f64::from(MAX_TRIALS)), chance, 0.0);
    while left > f64::from(SINGLES) {
        let middle = (left / 2.0).floor() + 1.0;
        let place = gamma::beta(stream, middle, left + 1.0 - middle);
        if place <= chance {
            successes += middle;
            left -= middle;
            chance = (chance - place) / (1.0 - place);
        } else {
            left = middle - 1.0;
            chance /= place;
        }
    }
    for single in 0..SINGLES {
        if f64::from(single) < left && stream.share() < chance {
            successes += 1.0;
        }
    }
    successes
}

/// How many arrivals come in a time of `mean`, when one comes in a time of 1 on average.
///
/// While the time is long, the moment of an arrival shortly before its end is drawn, which follows a gamma distribution. When it comes after the end
/// all the same, those before it lie evenly up to it, and a binomial draw says how many are in time.
pub(super) fn poisson(stream: &mut Stream, mean: f64) -> f64 {
    let (mut left, mut arrivals) = (mean.min(f64::from(MAX_TRIALS)), 0.0);
    for _ in 0..TRIES {
        if left <= SHORT {
            break;
        }
        let next = (left * 7.0 / 8.0).floor();
        let moment = gamma::drawn(stream, next);
        if moment >= left {
            return arrivals + binomial(stream, next - 1.0, left / moment);
        }
        arrivals += next;
        left -= moment;
    }
    let (end, mut product) = (exp(-left), stream.share());
    for _ in 0..TRIES {
        if product <= end {
            break;
        }
        arrivals += 1.0;
        product *= stream.share();
    }
    arrivals
}
