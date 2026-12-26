//! The search for a free relationship id.

use std::collections::HashSet;

/// The `rId` numbers of a relationships part, walked up once however many ids are taken (see `RelsTree::id_walk`).
pub(in crate::write) struct IdWalk {
    pub(super) used: HashSet<String>,
    pub(super) n: u32,
}

impl IdWalk {
    /// The least `rId` not in use, which is then in use. `None` only if the numbers run out.
    pub(in crate::write) fn next(&mut self) -> Option<String> {
        // An `Id` is in use as it is written, as the reader tells two that differ only in case apart.
        first_free(&mut self.n, |id| self.used.insert(id.to_owned()))
    }
}

/// The least `rId` past `n` that `has` does not know, which it is asked in lower case, as `Id`s are compared. `n` goes up to the number given, so that a walk goes up the numbers once, and
/// `tried` is told of each number. `None` only if the numbers run out.
pub(in crate::write) fn least_free_rid(n: &mut u32, has: impl Fn(&str) -> bool, tried: impl Fn(usize)) -> Option<String> {
    first_free(n, |id| {
        tried(1);
        !has(&id.to_ascii_lowercase())
    })
}

/// The first `rId` past `n` that `is_free` says is free, with `n` at its number. `None` only if the numbers run out.
fn first_free(n: &mut u32, mut is_free: impl FnMut(&str) -> bool) -> Option<String> {
    loop {
        *n = n.checked_add(1)?;
        let id = format!("rId{n}");
        if is_free(&id) {
            return Some(id);
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/vsdx/src/write/trees/parts/id_walk/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/vsdx/src/write/trees/parts/id_walk/kani_proofs.rs"]
mod kani_proofs;
