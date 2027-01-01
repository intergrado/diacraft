//! The raise of the shape numbers of a master that starts too low, over plain numbers.

/// The lowest shape number of a master that the program that opens the file shows.
pub(super) const LOWEST_SHOWN: u32 = 4;

/// A number that names no shape of a master that was raised: all its shapes are numbered from 5.
const NO_SHAPE: u32 = 1;

/// What the numbers of a master are raised by whose lowest is `low`: 1 becomes 5, and 0 too. `None` for a master that keeps its numbers.
pub(super) fn raise_from(low: u32) -> Option<u32> {
    (low < LOWEST_SHOWN).then_some(if low == 0 { 5 } else { 4 })
}

/// The number `id` raised by `raise`, or `None` where it is too large to be raised. The largest number of all is that of a deleted member, and no shape gets it.
pub(super) fn raised(id: u32, raise: u32) -> Option<u32> {
    id.checked_add(raise).filter(|new| *new < u32::MAX)
}

/// What is said after the raise in place of `id`, a number that names a shape of the master where `held` holds it, or `None` where it stays. A number that names no shape is raised too where a shape
/// is given that number, so that it goes on naming none.
pub(super) fn named_after(id: u32, raise: u32, held: impl Fn(u32) -> bool) -> Option<u32> {
    let is_given = id.checked_sub(raise).is_some_and(&held);
    (held(id) || is_given).then(|| raised(id, raise).unwrap_or(NO_SHAPE))
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/vsdx/src/write/master_numbers/raise/kani_proofs.rs"]
mod kani_proofs;
