//! The looks at rows and formulas that one save has for its paths, taken before each look.

use std::cell::Cell;

/// What is left of [`super::MOST_LOOKS`]: `None` when they are used up.
pub(super) struct Looks(Cell<Option<usize>>);

impl Looks {
    pub(super) fn of(most: usize) -> Looks {
        Looks(Cell::new(Some(most)))
    }

    /// Takes `wanted` looks. → whether there were as many.
    pub(super) fn take(&self, wanted: usize) -> bool {
        self.0.set(self.0.get().and_then(|left| left.checked_sub(wanted)));
        self.0.get().is_some()
    }

    pub(super) fn are_left(&self) -> bool {
        self.0.get().is_some()
    }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/vsdx/src/pages/path_rows/looks/kani_proofs.rs"]
mod kani_proofs;
