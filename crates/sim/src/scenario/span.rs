//! A time that is always the same.

use super::Fault;
use crate::time::{Ticks, TimeUnit, exact};

/// A length of time with its unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub value: f64,
    pub unit: TimeUnit,
}

impl Span {
    /// What makes it no time, if anything does: a time is from 0 to 36,500 days.
    #[must_use]
    pub fn fault(&self) -> Option<Fault> {
        if !self.value.is_finite() {
            Some(Fault::NoNumber)
        } else if self.value < 0.0 {
            Some(Fault::Negative)
        } else if self.value * exact(self.unit.ticks()) > exact(Ticks::MOST.0) {
            Some(Fault::TooLong)
        } else {
            None
        }
    }
}
