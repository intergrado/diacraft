//! What became of a write that the page's store answered.

use crate::host::store_refusal::StoreRefusal;

/// What became of a write that the page's store answered.
pub(super) enum Ended {
    /// The copy is in the store, or was refused.
    Answered(Result<(), StoreRefusal>),
    /// The store was full, and the copy of this id was taken away: the write is asked for once more.
    MadeRoom(String),
}
