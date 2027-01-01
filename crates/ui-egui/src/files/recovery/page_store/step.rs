//! How far the write of a copy to the page's store is.

use std::sync::mpsc::Receiver;

use crate::host::recovery_host::Kept;
use crate::host::store_refusal::StoreRefusal;

/// How far the write of a copy to the page's store is.
pub(super) enum Step {
    /// The store writes.
    Writing(Receiver<Result<(), StoreRefusal>>),
    /// The store had no room: what it holds is asked for.
    Listing(Receiver<Result<Vec<Kept>, String>>),
    /// Its oldest copy, of this id, is taken away.
    Clearing { id: String, answer: Receiver<Result<(), String>> },
}
