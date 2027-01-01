//! A cell's place in the page's cell list: the index into [`Graph::cells`](crate::read::cells::Graph::cells), from 0, in document order.

/// A cell's place in the page's cell list: the index into [`Graph::cells`](crate::read::cells::Graph::cells), from 0, in document order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CellId(pub(super) u32);

impl CellId {
    /// The id of the first cell, for a graph that a label's text is read in alone.
    pub(crate) const FIRST: CellId = CellId(0);

    /// The index into [`Graph::cells`](crate::read::cells::Graph::cells).
    pub fn index(self) -> usize {
        self.0 as usize
    }

    pub(super) fn at(i: usize) -> Option<CellId> {
        u32::try_from(i).ok().map(CellId)
    }
}
