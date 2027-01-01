//! The caps of a save as shipped: each is the one it is given.

/// The most bytes a save copies of the master parts that masters share.
pub(crate) fn copied_bytes(cap: u64) -> u64 {
    cap
}

/// The most bytes of the items of DiaCraft's data that a solution part takes.
pub(crate) fn carried_bytes(cap: u64) -> u64 {
    cap
}

/// The most XML items of a page or master part.
pub(crate) fn part_items(cap: usize) -> usize {
    cap
}

/// The most XML items of one shape of a page or master part.
pub(crate) fn tree_items(cap: usize) -> usize {
    cap
}
