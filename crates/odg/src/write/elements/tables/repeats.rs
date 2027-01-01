//! The places that one element of a table stands for, over plain numbers: how a repeated row or cell is cut where one of its places gets an element of its own.

/// The places of a repeated element that were passed and go on standing together, until one of them needs an element of its own.
#[derive(Default)]
pub(super) struct Passed(u32);

impl Passed {
    /// Takes the next place. `Some` when it needs an element of its own: the places before it that go into one element first, 0 for none.
    pub(super) fn next(&mut self, has_own: bool) -> Option<u32> {
        if has_own {
            return Some(std::mem::take(&mut self.0));
        }
        self.0 = self.0.saturating_add(1);
        None
    }

    /// The places after the last one with an element of its own, 0 for none.
    pub(super) fn rest(self) -> u32 {
        self.0
    }
}

/// The places before the place `offset` of an element that stands for `repeated`, and those after it.
pub(super) fn around(repeated: u32, offset: u32) -> (u32, u32) {
    (offset, repeated.saturating_sub(offset).saturating_sub(1))
}

/// Whether the place `at`, counted from the first of an element that stands for `repeated`, is one of the element's; when it is not, `at` is counted from the first place after them.
pub(super) fn holds(repeated: u32, at: &mut u32) -> bool {
    let held = *at < repeated;
    if !held {
        *at = at.saturating_sub(repeated);
    }
    held
}

/// The cells that a row lacks up to the place `at`, whose cells stand for `held` places: each is one that the read draws empty.
pub(super) fn lacking(held: u32, at: u32) -> u32 {
    at.saturating_add(1).saturating_sub(held)
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/odg/src/write/elements/tables/repeats/kani_proofs.rs"]
mod kani_proofs;
