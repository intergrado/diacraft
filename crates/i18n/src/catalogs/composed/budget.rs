//! What is left for the lookups of one text.

use std::cell::Cell;

use crate::limits::MAX_REASON_STEPS;

/// The most lookups that one text may take when it is taken apart.
pub(crate) const MOST_LOOKUPS: usize = 64;

/// What is left for the lookups of one text: how many, and how many steps of matching a text with a row. Every part and every value of it takes from the same.
pub(crate) struct Budget {
    pub(crate) lookups: Cell<usize>,
    pub(crate) steps: Cell<usize>,
}

impl Budget {
    /// The budget of one text: [`MOST_LOOKUPS`] lookups and the steps that one text may take to match ([`MAX_REASON_STEPS`]).
    pub(crate) fn new() -> Budget {
        Budget { lookups: Cell::new(MOST_LOOKUPS), steps: Cell::new(MAX_REASON_STEPS) }
    }

    /// Takes one lookup. `false` when none is left.
    pub(crate) fn take_lookup(&self) -> bool {
        self.lookups.get().checked_sub(1).map(|left| self.lookups.set(left)).is_some()
    }

    /// Takes `n` steps of matching. `false` when fewer are left.
    pub(crate) fn take_steps(&self, n: usize) -> bool {
        self.steps.get().checked_sub(n).map(|left| self.steps.set(left)).is_some()
    }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/i18n/src/catalogs/composed/budget/kani_proofs.rs"]
mod kani_proofs;
