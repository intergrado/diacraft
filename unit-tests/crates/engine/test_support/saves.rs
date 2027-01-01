//! On which threads saves were made: a window that saves on its own thread stops answering until the file is made, so its tests ask that no save was made there.

use std::sync::{Mutex, PoisonError};
use std::thread::ThreadId;

/// The threads of this process that have made a save, and how many files each has made in memory.
static MADE: Mutex<Vec<(ThreadId, u64)>> = Mutex::new(Vec::new());

/// A save was made on this thread.
pub(crate) fn made() {
    let here = std::thread::current().id();
    let mut made = MADE.lock().unwrap_or_else(PoisonError::into_inner);
    match made.iter_mut().find(|(thread, _)| *thread == here) {
        Some((_, files)) => *files = files.saturating_add(1),
        None => made.push((here, 1)),
    }
}

/// How many files the saves of this process, and `file.check_compatibility`, have made in memory on `thread`.
#[must_use]
pub fn made_on(thread: ThreadId) -> u64 {
    let made = MADE.lock().unwrap_or_else(PoisonError::into_inner);
    made.iter().find(|(at, _)| *at == thread).map_or(0, |(_, files)| *files)
}
