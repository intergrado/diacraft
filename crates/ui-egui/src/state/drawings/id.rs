//! The number that names one open drawing for as long as the program runs.

use std::num::NonZeroU32;

/// Which open drawing: a number from 1 that no second drawing of the run is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DrawingId(pub(crate) NonZeroU32);

/// Gives the drawings their numbers: each is one more than the one before, and none is given again.
#[derive(Debug, Default)]
pub(crate) struct Counter {
    /// The number given last; 0 before the first one.
    last: u32,
}

impl Counter {
    /// The number of the next drawing, or `None` once every number has been given.
    pub(crate) fn next_id(&mut self) -> Option<DrawingId> {
        self.last = self.last.checked_add(1)?;
        NonZeroU32::new(self.last).map(DrawingId)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/state/drawings/id/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/state/drawings/id/kani_proofs.rs"]
mod kani_proofs;
