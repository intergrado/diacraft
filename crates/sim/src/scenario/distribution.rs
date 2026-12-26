//! The ways a time can be drawn: a constant, BPSim's twelve distributions and a list of points.

use libm::{exp, log};

use super::Fault;
use crate::limits::{MAX_PARTS, MAX_POINTS, MAX_TRIALS};
use crate::random::{between, mean_of_points};

/// How far the shares of the points may miss 1. The last digits of the sum are no miss.
const SHARES_MISS: f64 = 0.001 + 1e-9;

/// What a time is drawn from, its numbers in the unit of its [`Timing`](super::Timing). A draw below 0 counts as 0.
#[derive(Clone, Debug, PartialEq)]
pub enum Distribution {
    /// The same value each time.
    Constant(f64),
    Uniform {
        min: f64,
        max: f64,
    },
    Triangular {
        min: f64,
        mode: f64,
        max: f64,
    },
    Normal {
        mean: f64,
        deviation: f64,
    },
    /// The normal values between `min` and `max`, not values pushed to the edge.
    TruncatedNormal {
        mean: f64,
        deviation: f64,
        min: f64,
        max: f64,
    },
    /// `mean` and `deviation` are of the drawn value, not of its logarithm.
    LogNormal {
        mean: f64,
        deviation: f64,
    },
    Exponential {
        mean: f64,
    },
    /// The sum of `k` equal exponential parts. `mean` is the mean of the sum.
    Erlang {
        mean: f64,
        k: u32,
    },
    /// Its mean is `shape` times `scale`.
    Gamma {
        shape: f64,
        scale: f64,
    },
    /// From 0 to 1, `shape` its alpha and `scale` its beta.
    Beta {
        shape: f64,
        scale: f64,
    },
    /// `shape` is its exponent.
    Weibull {
        shape: f64,
        scale: f64,
    },
    /// A whole number.
    Poisson {
        mean: f64,
    },
    /// The number of successes.
    Binomial {
        trials: u32,
        probability: f64,
    },
    /// One of the points, or with `between` a value on the line between two of them.
    Points {
        points: Vec<Point>,
        between: bool,
    },
}

/// A point of a distribution that a person wrote down: a value and how likely it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub share: f64,
    pub value: f64,
}

impl Distribution {
    /// What makes its numbers no distribution, if anything does.
    #[must_use]
    pub fn fault(&self) -> Option<Fault> {
        if !self.has_numbers() {
            return Some(Fault::NoNumber);
        }
        let rules: &[(bool, Fault)] = match *self {
            Self::Constant(value) => &[(value >= 0.0, Fault::Negative)],
            Self::Uniform { min, max } => &[(min <= max, Fault::LowestAboveHighest)],
            Self::Triangular { min, mode, max } => &[(min <= max, Fault::LowestAboveHighest), (min <= mode && mode <= max, Fault::ModeOutside)],
            Self::Normal { deviation, .. } => &[(deviation >= 0.0, Fault::Deviation)],
            Self::TruncatedNormal { deviation, min, max, .. } => &[(deviation >= 0.0, Fault::Deviation), (min <= max, Fault::LowestAboveHighest)],
            Self::LogNormal { mean, deviation } => &[(mean > 0.0, Fault::Mean), (deviation >= 0.0, Fault::Deviation)],
            Self::Exponential { mean } => &[(mean > 0.0, Fault::Mean)],
            Self::Erlang { mean, k } => &[(mean > 0.0, Fault::Mean), ((1..=MAX_PARTS).contains(&k), Fault::Parts)],
            Self::Gamma { shape, scale } | Self::Beta { shape, scale } | Self::Weibull { shape, scale } => {
                &[(shape > 0.0, Fault::Shape), (scale > 0.0, Fault::Scale)]
            }
            Self::Poisson { mean } => &[((0.0..=f64::from(MAX_TRIALS)).contains(&mean), Fault::MeanOutside)],
            Self::Binomial { trials, probability } => {
                &[(trials <= MAX_TRIALS, Fault::Trials), ((0.0..=1.0).contains(&probability), Fault::Probability)]
            }
            Self::Points { ref points, .. } => return points_fault(points),
        };
        rules.iter().find(|(holds, _)| !holds).map(|(_, fault)| *fault)
    }

    /// Roughly the middle of what is drawn, for a hint beside a field: the mean, and for a truncated normal the nearest to it that the limits allow.
    /// It can be below 0, as a draw can. For numbers without a [`fault`](Self::fault).
    #[must_use]
    pub fn about(&self) -> f64 {
        let middle = match *self {
            Self::Constant(value) => value,
            Self::Uniform { min, max } => between(min, max, 0.5),
            Self::Triangular { min, mode, max } => (min + mode + max) / 3.0,
            Self::TruncatedNormal { mean, min, max, .. } => mean.max(min).min(max),
            Self::Normal { mean, .. }
            | Self::LogNormal { mean, .. }
            | Self::Exponential { mean }
            | Self::Erlang { mean, .. }
            | Self::Poisson { mean } => mean,
            Self::Gamma { shape, scale } => shape * scale,
            Self::Beta { shape, scale } => 1.0 / (1.0 + scale / shape),
            Self::Weibull { shape, scale } => scale * factorial(1.0 / shape),
            Self::Binomial { trials, probability } => f64::from(trials) * probability,
            Self::Points { ref points, between: line } => mean_of_points(points, line),
        };
        middle.clamp(f64::MIN, f64::MAX)
    }

    /// The largest value it can give, where it has one. For numbers without a [`fault`](Self::fault).
    pub(crate) fn most(&self) -> Option<f64> {
        match *self {
            Self::Constant(value) => Some(value),
            Self::Uniform { max, .. } | Self::Triangular { max, .. } => Some(max),
            Self::TruncatedNormal { mean, deviation, min, max } => Some(if deviation > 0.0 { max } else { mean.max(min).min(max) }),
            Self::Normal { mean, deviation } | Self::LogNormal { mean, deviation } => (deviation <= 0.0).then_some(mean),
            Self::Beta { .. } => Some(1.0),
            Self::Poisson { mean } => (mean <= 0.0).then_some(0.0),
            Self::Binomial { trials, probability } => Some(if probability > 0.0 { f64::from(trials) } else { 0.0 }),
            Self::Points { ref points, .. } => points.iter().filter(|point| point.share > 0.0).map(|point| point.value).reduce(f64::max),
            Self::Exponential { .. } | Self::Erlang { .. } | Self::Gamma { .. } | Self::Weibull { .. } => None,
        }
    }

    /// Whether each of its numbers is finite. The points of a list count when there are few enough of them.
    fn has_numbers(&self) -> bool {
        match *self {
            Self::Constant(value) => value.is_finite(),
            Self::Uniform { min, max } => min.is_finite() && max.is_finite(),
            Self::Triangular { min, mode, max } => min.is_finite() && mode.is_finite() && max.is_finite(),
            Self::Normal { mean, deviation } | Self::LogNormal { mean, deviation } => mean.is_finite() && deviation.is_finite(),
            Self::TruncatedNormal { mean, deviation, min, max } => mean.is_finite() && deviation.is_finite() && min.is_finite() && max.is_finite(),
            Self::Exponential { mean } | Self::Erlang { mean, .. } | Self::Poisson { mean } => mean.is_finite(),
            Self::Gamma { shape, scale } | Self::Beta { shape, scale } | Self::Weibull { shape, scale } => shape.is_finite() && scale.is_finite(),
            Self::Binomial { probability, .. } => probability.is_finite(),
            Self::Points { ref points, .. } => {
                points.len() > MAX_POINTS || points.iter().all(|point| point.share.is_finite() && point.value.is_finite())
            }
        }
    }
}

/// `x!` for any number from 0 on, to nine digits: Stirling's series for `(x + 8)!`, divided by the eight numbers up to it.
fn factorial(x: f64) -> f64 {
    // Far past the largest factorial that is a number, so that no infinity is taken from another.
    let x = x.min(1e6);
    let z = x + 9.0;
    let series = 1.0 / (12.0 * z) - 1.0 / (360.0 * z * z * z) + 1.0 / (1_260.0 * z * z * z * z * z);
    let whole = exp((z - 0.5) * log(z) - z + log(std::f64::consts::TAU) / 2.0 + series);
    (1..=8_u8).fold(whole, |rest, step| rest / (x + f64::from(step)))
}

/// What makes `points` no distribution, if anything does. Their numbers are finite.
fn points_fault(points: &[Point]) -> Option<Fault> {
    if points.is_empty() {
        return Some(Fault::NoPoints);
    }
    if points.len() > MAX_POINTS {
        return Some(Fault::TooManyPoints(points.len()));
    }
    if points.iter().any(|point| point.share < 0.0) {
        return Some(Fault::PointShare);
    }
    let sum: f64 = points.iter().map(|point| point.share).sum();
    ((sum - 1.0).abs() > SHARES_MISS).then_some(Fault::PointShares(sum))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/scenario/distribution/tests.rs"]
mod tests;
