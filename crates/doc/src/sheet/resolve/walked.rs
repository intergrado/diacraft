//! How many sheets cells have been looked for on past their own.

use std::cell::Cell;

use super::Resolver;

/// How many sheets cells have been looked for on past their own: the master shape, each style of a chain (one that is passed over too) and the root style. A cell its own sheet answers adds none, and
/// one that nothing holds adds as many as there are, up to [`MAX_STYLE_STEPS`](super::MAX_STYLE_STEPS) and two.
#[derive(Default)]
pub(super) struct Walked(Cell<u64>);

impl Walked {
    pub(super) fn one_more(&self) {
        self.0.set(self.0.get().saturating_add(1));
    }
}

impl Resolver<'_> {
    /// How many sheets cells have been looked for on past their own since the resolver was made: the master shape, the styles and the root. A caller that charges for a read what the read costs asks it
    /// before and after one.
    pub fn sheets_walked(&self) -> u64 {
        self.walked.0.get()
    }
}
