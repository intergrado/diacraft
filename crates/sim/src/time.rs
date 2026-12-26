//! The clock of a run: whole microseconds from its start.

mod unit;

pub use unit::TimeUnit;

use crate::limits::MAX_DAYS;

/// A time on the run's clock, or a length of time, in microseconds.
///
/// A whole number, so that a sum of times never depends on the order it was added in. It is at most [`Ticks::MOST`], which is under 2^53, so that
/// each is an exact `f64`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ticks(pub u64);

impl Ticks {
    /// The start of the clock, or no time at all.
    pub const ZERO: Self = Self(0);

    /// The longest time: 36,500 days, 100 years.
    pub const MOST: Self = Self(MAX_DAYS * TimeUnit::Day.ticks());

    /// `value` units as whole ticks, rounded to the nearest, half a tick away from zero. What is below 0 or no number gives [`Ticks::ZERO`], what is
    /// above [`Ticks::MOST`] gives that.
    #[must_use]
    pub fn of(value: f64, unit: TimeUnit) -> Self {
        let ticks = (value * exact(unit.ticks())).round();
        if ticks.is_nan() || ticks <= 0.0 {
            Self::ZERO
        } else if ticks >= exact(Self::MOST.0) {
            Self::MOST
        } else {
            Self(whole(ticks))
        }
    }

    /// This time and `by` after it, at most [`Ticks::MOST`].
    #[must_use]
    pub fn later(self, by: Self) -> Self {
        Self(self.0.saturating_add(by.0)).min(Self::MOST)
    }

    /// The time as a number of `unit`.
    #[must_use]
    pub fn in_unit(self, unit: TimeUnit) -> f64 {
        exact(self.0) / exact(unit.ticks())
    }
}

/// `n` as a float: `n` itself up to 2^53, and the nearest float past it.
#[expect(
    clippy::cast_precision_loss,
    reason = "exact up to 2^53, which no time of the run passes; a larger count gives the nearest float, as its documentation says"
)]
pub(crate) fn exact(n: u64) -> f64 {
    n as f64
}

/// `n`, a sum of times or of their products, as the nearest float.
#[expect(clippy::cast_precision_loss, reason = "a sum is wanted to the last digit a float has, and the nearest float is that")]
pub(crate) fn wide(n: u128) -> f64 {
    n as f64
}

/// The whole number of ticks `value` holds.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the caller holds it between 0 and `Ticks::MOST`, and a cast of a float never wraps"
)]
fn whole(value: f64) -> u64 {
    value as u64
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/sim/src/time/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/sim/src/time/kani_proofs.rs"]
mod kani_proofs;
