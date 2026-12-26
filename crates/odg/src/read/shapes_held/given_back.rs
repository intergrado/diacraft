//! What a read gives back of the items it took: of a thing that was made to be judged, and that nothing holds once it was.

use crate::read::Reader;

impl Reader<'_> {
    /// Gives `n` of the items taken back: what they paid for was held, and is gone. **The caller says so once it is**, and never of more than it took for that thing: what a read has taken is what the
    /// model holds. The most given back at once is what the read held beside the model ([`crate::ReadCost::transient_bytes`]).
    ///
    /// **All that a read gives back is at most what it may take** ([`Limits::max_items`](crate::Limits::max_items)): the items hold the work of a read too, and the data of a style is read again for
    /// each of the shapes that name it.
    pub(crate) fn give_back(&mut self, n: usize) {
        let left = (self.limits.max_items as u64).saturating_sub(self.shapes.given_back);
        let n = (n as u64).min(self.report.work.items).min(left);
        self.shapes.given_back = self.shapes.given_back.saturating_add(n);
        self.report.work.items = self.report.work.items.saturating_sub(n);
        self.report.work.most_items_given_back = self.report.work.most_items_given_back.max(n);
        self.items_left = self.items_left.saturating_add(usize::try_from(n).unwrap_or(usize::MAX)).min(self.limits.max_items);
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/shapes_held/given_back/tests.rs"]
mod tests;
