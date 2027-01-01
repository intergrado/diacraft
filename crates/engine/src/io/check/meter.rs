//! The steps a comparison takes, counted in one place and charged **before the work is done**.
//!
//! The checker reads back a file that may be hostile, so every loop it makes is either linear in what it walks or paid for first. A step is a unit of what is walked (a shape, a cell, a row, a node
//! compared); a scan of a list for each item of another list is `len * len` steps, charged before the first comparison. A comparison that is past its budget does not go on: the functions that decide
//! whether a thing is kept answer "kept" (never a difference that was not found), and [`Meter::exhausted`] says the walk is to stop with [`Stop`].

use std::cell::Cell;

/// The comparison is past what it may take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stop;

/// The steps taken so far and the most the comparison may take.
#[derive(Debug)]
pub(crate) struct Meter {
    steps: Cell<u64>,
    max: u64,
}

impl Meter {
    /// A meter with nothing taken and `max` to take.
    pub(crate) fn new(max: u64) -> Meter {
        Meter { steps: Cell::new(0), max }
    }

    /// Lets the comparison take `max` steps in all, where that is more than it could: it was given more to walk.
    pub(crate) fn allow(&mut self, max: u64) {
        self.max = self.max.max(max);
    }

    /// Takes `n` steps. → whether the comparison is still within its budget: **a caller that is not may not do the work it was charging for**.
    pub(crate) fn charge(&self, n: usize) -> bool {
        let taken = self.steps.get().saturating_add(u64::try_from(n).unwrap_or(u64::MAX));
        self.steps.set(taken);
        taken <= self.max
    }

    /// The steps that are left, for a walk that counts its own down.
    pub(crate) fn left(&self) -> u64 {
        self.max.saturating_sub(self.steps.get())
    }

    /// Whether the steps taken are past the budget.
    pub(crate) fn exhausted(&self) -> bool {
        self.steps.get() > self.max
    }

    /// Ends the walk with [`Stop`] when the budget is gone.
    pub(crate) fn check(&self) -> Result<(), Stop> {
        if self.exhausted() { Err(Stop) } else { Ok(()) }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/check/meter/probes.rs"]
mod probes;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/check/meter/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/io/check/meter/kani_proofs.rs"]
mod kani_proofs;
