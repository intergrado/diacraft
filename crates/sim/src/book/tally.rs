//! The running figures behind a spread of times.

use crate::results::Spread;
use crate::time::{Ticks, wide};

/// How many times were added, the least and the most of them, and their sum and sum of squares, all in whole ticks.
///
/// Both sums are exact. With times up to [`Ticks::MOST`] they fit a `u128` for each of the 20,000,000 happenings of a run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Tally {
    count: u64,
    least: Ticks,
    most: Ticks,
    sum: u128,
    squares: u128,
}

impl Tally {
    /// Adds `time`. One that the count or a sum has no room for is passed over, so that the figures stay those of the times counted.
    pub(crate) fn add(&mut self, time: Ticks) {
        let value = u128::from(time.0);
        let squares = value.checked_mul(value).and_then(|square| self.squares.checked_add(square));
        let (Some(count), Some(sum), Some(squares)) = (self.count.checked_add(1), self.sum.checked_add(value), squares) else { return };
        self.least = if self.count == 0 { time } else { self.least.min(time) };
        self.most = self.most.max(time);
        (self.count, self.sum, self.squares) = (count, sum, squares);
    }

    /// The six figures of the times added, all 0 when there is none.
    pub(crate) fn spread(&self) -> Spread {
        if self.count == 0 {
            return Spread::default();
        }
        let n = u128::from(self.count);
        let (mean, rest) = (self.sum / n, self.sum % n);
        Spread {
            count: self.count,
            least: self.least,
            most: self.most,
            total: self.sum,
            // The mean is no more than the most time and the rest is under the count, so both are exact floats.
            average: wide(mean) + wide(rest) / wide(n),
            deviation: self.deviation(n, mean, rest),
        }
    }

    /// The standard deviation of the whole group, divided by `n`, where the sum is `mean * n + rest`.
    ///
    /// The squares about the exact mean are `squares - mean * (sum + rest)`, less `rest * rest / n`. All but the last part of that are whole numbers, so two
    /// times a tick apart near 100 years still differ, where floats of the squares would agree.
    fn deviation(&self, n: u128, mean: u128, rest: u128) -> f64 {
        // `rest` is under `n`, which is a `u64`, so its square fits.
        let square = rest * rest;
        let product = self.sum.checked_add(rest).and_then(|sum| mean.checked_mul(sum));
        let whole = product.and_then(|product| self.squares.checked_sub(product)).and_then(|about| about.checked_sub(square / n));
        // Sums of the same times never fail to take these from each other.
        let Some(whole) = whole else { return 0.0 };
        ((wide(whole) - wide(square % n) / wide(n)) / wide(n)).sqrt()
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/book/tally/tests.rs"]
mod tests;
