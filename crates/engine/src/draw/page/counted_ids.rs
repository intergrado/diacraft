//! The highest `ID` of a page as its new shapes count from it: a shape with an `ID` above [`COUNTED_ID_LIMIT`] is a stray, kept, found and saved as any other, and raises nothing,
//! so that one of them does not use up the `ID`s of its page.

use diacraft_doc::{COUNTED_ID_LIMIT, MAX_SHAPES_PER_PAGE};

/// `id` as it counts toward the highest of its page: itself, and 0 for a stray's.
pub(crate) fn counted(id: u32) -> u32 {
    if id > COUNTED_ID_LIMIT { 0 } else { id }
}

/// The highest of `ids` that counts, 0 for none: the `ID`s of new shapes are the ones after it. It is `u32::MAX` when fewer `ID`s are left up to the limit than a page may hold shapes, so that the
/// `checked_add` of each caller refuses. A run of new `ID`s therefore ends at the limit at the most, below every stray, and no caller has to look for one.
pub(crate) fn counted_highest(ids: impl IntoIterator<Item = u32>) -> u32 {
    let highest = ids.into_iter().map(counted).max().unwrap_or(0);
    let left = usize::try_from(COUNTED_ID_LIMIT.saturating_sub(highest)).unwrap_or(usize::MAX);
    if left < MAX_SHAPES_PER_PAGE { u32::MAX } else { highest }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/page/counted_ids/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/page/counted_ids/kani_proofs.rs"]
mod kani_proofs;
