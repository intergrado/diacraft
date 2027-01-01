//! What tells a master from another that has its `ID`.

use std::fmt;
use std::sync::atomic::{AtomicU32, Ordering};

/// What tells a master from another that has its `ID` later. An `ID` is given again once its master is gone, and `UniqueID` and
/// `BaseID` may be missing, shared or changed, so neither says which master one is. A mark is made with each master, is copied with it
/// and is in no file: an Undo gives a master back with its mark, and a master added to a document gets a new one.
///
/// Marks are **equal** whatever they are, and look alike in debug text, so that a drawing read again is the drawing that was written.
/// [`MasterMark::same`] tells them apart.
///
/// It is 32 bits so that it takes no room of its own in a [`Master`](super::Master), whose price in memory is measured.
#[derive(Clone)]
pub struct MasterMark(u32);

impl MasterMark {
    /// Whether the two marks are of one master.
    pub fn same(&self, other: &MasterMark) -> bool {
        self.0 == other.0
    }
}

impl Default for MasterMark {
    /// A mark that no other master has.
    fn default() -> MasterMark {
        static MADE: AtomicU32 = AtomicU32::new(0);
        MasterMark(MADE.fetch_add(1, Ordering::Relaxed))
    }
}

impl fmt::Debug for MasterMark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MasterMark")
    }
}

impl PartialEq for MasterMark {
    fn eq(&self, _: &MasterMark) -> bool {
        true
    }
}

impl Eq for MasterMark {}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/doc/src/parts/part/master_mark/tests.rs"]
mod tests;
