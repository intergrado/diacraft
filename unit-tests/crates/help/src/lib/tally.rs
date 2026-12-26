//! Work tallies for tests: how many times the embedded help tree has been read.

use std::sync::atomic::{AtomicUsize, Ordering};

static TREE_READS: AtomicUsize = AtomicUsize::new(0);

/// The embedded help tree was read, and so its tables inflated.
pub(crate) fn tree_read() {
    TREE_READS.fetch_add(1, Ordering::Relaxed);
}

/// How many times it has been read in this process.
pub(crate) fn tree_reads() -> usize {
    TREE_READS.load(Ordering::Relaxed)
}
