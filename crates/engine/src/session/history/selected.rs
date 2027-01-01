//! What was selected at one end of a step of the history, just before it or just after it, for its Undo or its Redo to select again.

use std::collections::HashSet;
use std::sync::Arc;

/// What was selected on the page on view just before a step or just after it, kept with the step for its Undo or its Redo to select again: the page, and the `ID`s, each
/// once, in their order. No `ID` says that nothing was selected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selected {
    pub(crate) page: u32,
    pub(crate) ids: Arc<[u32]>,
}

impl Selected {
    /// `ids` selected on `page`: each `ID` is kept once, where it is first.
    pub fn of(page: u32, ids: &[u32]) -> Self {
        let mut seen = HashSet::with_capacity(ids.len());
        Selected { page, ids: ids.iter().copied().filter(|id| seen.insert(*id)).collect() }
    }

    /// The bytes the list holds, charged to the step that keeps it.
    pub(super) fn bytes(&self) -> u64 {
        u64::try_from(std::mem::size_of_val(&*self.ids)).unwrap_or(u64::MAX)
    }
}
