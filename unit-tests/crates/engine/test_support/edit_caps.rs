//! The lower figures of one edit that a test sets on its thread, for the tests of what is said of the connectors and groups an edit gives up without a drawing of thousands of them.

use std::cell::Cell;

thread_local! {
    static TRIES: Cell<Option<usize>> = const { Cell::new(None) };
    static WORK: Cell<Option<u64>> = const { Cell::new(None) };
    static MEMBERS: Cell<Option<usize>> = const { Cell::new(None) };
}

/// From now on, an edit of the calling thread routes `to` connectors again at the most.
pub fn lower_tries(to: usize) {
    TRIES.with(|c| c.set(Some(to)));
}

/// From now on, an edit of the calling thread has `to` steps of routing work.
pub fn lower_work(to: u64) {
    WORK.with(|c| c.set(Some(to)));
}

/// From now on, the group refits of an edit of the calling thread read `to` members at the most.
pub fn lower_members(to: usize) {
    MEMBERS.with(|c| c.set(Some(to)));
}

/// The connectors a test let the calling thread's edits route again, if it did.
pub(crate) fn tries() -> Option<usize> {
    TRIES.with(Cell::get)
}

/// The routing work a test gave the calling thread's edits, if it did.
pub(crate) fn work() -> Option<u64> {
    WORK.with(Cell::get)
}

/// The members a test let the calling thread's group refits read, if it did.
pub(crate) fn members() -> Option<usize> {
    MEMBERS.with(Cell::get)
}
