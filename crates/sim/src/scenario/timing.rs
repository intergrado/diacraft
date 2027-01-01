//! A time that a run draws anew for each token.

use super::{Distribution, Fault, Span};
use crate::time::{Ticks, TimeUnit};

/// A distribution of times with the unit of its numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct Timing {
    pub draw: Distribution,
    pub unit: TimeUnit,
}

impl Timing {
    /// What makes it no time, if anything does: a fault of its distribution, or a constant that is no [`Span`].
    #[must_use]
    pub fn fault(&self) -> Option<Fault> {
        match self.draw {
            Distribution::Constant(value) => Span { value, unit: self.unit }.fault(),
            _ => self.draw.fault(),
        }
    }

    /// Whether every draw is no time at all, on the run's clock.
    pub(crate) fn is_never_any_time(&self) -> bool {
        self.draw.most().is_some_and(|most| Ticks::of(most, self.unit) == Ticks::ZERO)
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/scenario/timing/tests.rs"]
mod tests;
