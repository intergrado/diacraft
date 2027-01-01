//! How far the history of a session's active document has come, for a caller that asks which steps a command made.

use std::ops::RangeInclusive;

use crate::session::DocId;

/// Which document of a session is active, and the number of a step of its history: the one made last ([`crate::Session::step_mark`]) or the newest that changed it
/// ([`crate::Session::newest_change`]). Two marks of the first kind taken round a command say which steps it made: an Undo and a Redo make none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepMark {
    pub(super) document: DocId,
    pub(super) made: u64,
}

impl StepMark {
    /// Whether the two marks are of the history of one document.
    pub fn same_document(&self, other: &StepMark) -> bool {
        self.document == other.document
    }

    /// The numbers of the steps made since `earlier`, the oldest first. None when `earlier` is a mark of another document of the session: the numbers of two histories say nothing of
    /// each other.
    pub fn since(&self, earlier: &StepMark) -> RangeInclusive<u64> {
        let known = if self.document == earlier.document { earlier.made } else { self.made };
        known.saturating_add(1)..=self.made
    }
}
