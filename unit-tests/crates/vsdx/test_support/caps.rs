//! The caps of a save, each made small by a test that asks for it: the cap that ships is a package of a gigabyte.

use std::cell::Cell;

thread_local! {
    static CARRIED_BYTES: Cell<Option<u64>> = const { Cell::new(None) };
    static COPIED_BYTES: Cell<Option<u64>> = const { Cell::new(None) };
    static PART_ITEMS: Cell<Option<usize>> = const { Cell::new(None) };
    static TREE_ITEMS: Cell<Option<usize>> = const { Cell::new(None) };
}

/// What `run` gives while a save on this thread copies at most `cap` bytes of the master parts that masters share.
pub fn with_copied_bytes<T>(cap: u64, run: impl FnOnce() -> T) -> T {
    let before = COPIED_BYTES.replace(Some(cap));
    let made = run();
    COPIED_BYTES.set(before);
    made
}

/// What `run` gives while the items of DiaCraft's data that a save on this thread puts in a solution part may take at most `cap` bytes.
pub fn with_carried_bytes<T>(cap: u64, run: impl FnOnce() -> T) -> T {
    let before = CARRIED_BYTES.replace(Some(cap));
    let made = run();
    CARRIED_BYTES.set(before);
    made
}

/// What `run` gives while a save on this thread makes no page or master part of more than `cap` XML items. The check of the file takes what it always takes.
pub fn with_part_items<T>(cap: usize, run: impl FnOnce() -> T) -> T {
    let before = PART_ITEMS.replace(Some(cap));
    let made = run();
    PART_ITEMS.set(before);
    made
}

/// What `run` gives while a save on this thread makes no shape of a page or master part of more than `cap` XML items. The check of the file takes what it always takes.
pub fn with_tree_items<T>(cap: usize, run: impl FnOnce() -> T) -> T {
    let before = TREE_ITEMS.replace(Some(cap));
    let made = run();
    TREE_ITEMS.set(before);
    made
}

/// The cap a test asked for, else `cap`.
pub(crate) fn carried_bytes(cap: u64) -> u64 {
    CARRIED_BYTES.get().unwrap_or(cap)
}

/// The cap a test asked for, else `cap`.
pub(crate) fn copied_bytes(cap: u64) -> u64 {
    COPIED_BYTES.get().unwrap_or(cap)
}

/// The cap a test asked for, else `cap`.
pub(crate) fn part_items(cap: usize) -> usize {
    PART_ITEMS.get().unwrap_or(cap)
}

/// The cap a test asked for, else `cap`.
pub(crate) fn tree_items(cap: usize) -> usize {
    TREE_ITEMS.get().unwrap_or(cap)
}
