//! What a read gives back of the items it took: of a thing that was made to be judged, and that nothing holds once it was.

mod counts;

use crate::error::OdgError;
use crate::read::Reader;
use counts::Counts;

impl Reader<'_> {
    /// Gives `n` of the items taken back: what they paid for was held, and is gone. **The caller says so once it is**, and never of more than it took for that thing: what a read has taken is what the
    /// model holds. The most given back at once is what the read held beside the model ([`crate::ReadCost::transient_bytes`]).
    ///
    /// **All that a read gives back is at most what it may take** ([`Limits::max_items`](crate::Limits::max_items)): the items hold the work of a read too, and the data of a style is read again for
    /// each of the shapes that name it.
    pub(crate) fn give_back(&mut self, n: usize) {
        let work = &mut self.report.work;
        let before =
            Counts { taken: work.items, room: self.items_left, given_back: self.shapes.given_back, most_at_once: work.most_items_given_back };
        let counts = before.with_given_back(n, self.limits.max_items);
        (work.items, work.most_items_given_back) = (counts.taken, counts.most_at_once);
        (self.items_left, self.shapes.given_back) = (counts.room, counts.given_back);
    }

    /// What `read` makes of a thing that has been read already and that nothing holds once it was looked at: the report says nothing of it, and what it took is given back. `None` where there is no room for it.
    pub(crate) fn aside<T>(&mut self, read: impl FnOnce(&mut Self) -> Result<T, OdgError>) -> Option<T> {
        let (cells_left, text_left, items) = (self.cells_left, self.text_left, self.report.work.items);
        let (cells, kept) = (self.report.stats.cells, self.report.kept.clone());
        let made = read(self).ok();
        (self.cells_left, self.text_left) = (cells_left, text_left);
        (self.report.stats.cells, self.report.kept) = (cells, kept);
        self.give_back(usize::try_from(self.report.work.items.saturating_sub(items)).unwrap_or(usize::MAX));
        made
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/shapes_held/given_back/tests.rs"]
mod tests;
