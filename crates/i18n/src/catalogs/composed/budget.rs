//! What is left for the lookups of one text.

use std::cell::{Cell, RefCell};

use crate::limits::MAX_REASON_STEPS;

/// The most lookups that one text may take when it is taken apart.
pub(crate) const MOST_LOOKUPS: usize = 64;

/// What is left for the lookups of one text: how many, and how many steps of matching a text with a row. Every part and every value of it takes from the same.
pub(crate) struct Budget {
    pub(crate) lookups: Cell<usize>,
    pub(crate) steps: Cell<usize>,
    /// The texts that could not be said, each with the most levels it was tried with.
    failed: RefCell<Vec<(String, usize)>>,
}

impl Budget {
    /// The budget of one text: [`MOST_LOOKUPS`] lookups and the steps that one text may take to match ([`MAX_REASON_STEPS`]).
    pub(crate) fn new() -> Budget {
        Budget { lookups: Cell::new(MOST_LOOKUPS), steps: Cell::new(MAX_REASON_STEPS), failed: RefCell::default() }
    }

    /// Takes one lookup. `false` when none is left.
    pub(crate) fn take_lookup(&self) -> bool {
        self.lookups.get().checked_sub(1).map(|left| self.lookups.set(left)).is_some()
    }

    /// Takes `n` steps of matching. `false` when fewer are left.
    pub(crate) fn take_steps(&self, n: usize) -> bool {
        self.steps.get().checked_sub(n).map(|left| self.steps.set(left)).is_some()
    }

    /// Whether `text` could not be said when it was tried with `depth` levels or more.
    pub(super) fn has_failed(&self, text: &str, depth: usize) -> bool {
        self.failed.borrow().iter().any(|(tried, levels)| *levels >= depth && tried == text)
    }

    /// Notes that `text` could not be said with `depth` levels.
    pub(super) fn note_failure(&self, text: &str, depth: usize) {
        self.failed.borrow_mut().push((text.to_owned(), depth));
    }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/i18n/src/catalogs/composed/budget/kani_proofs.rs"]
mod kani_proofs;
