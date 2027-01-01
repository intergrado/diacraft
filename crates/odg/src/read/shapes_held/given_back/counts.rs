//! What a read has taken and given back, in items.

/// What a read has taken and given back, in items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Counts {
    /// What was taken and not given back.
    pub(super) taken: u64,
    /// What may be taken still.
    pub(super) room: usize,
    /// All that was given back.
    pub(super) given_back: u64,
    /// The most that was given back at once.
    pub(super) most_at_once: u64,
}

impl Counts {
    /// The counts once `n` items more are given back to a read that may take `max_items`: no more of them than are taken, nor than are left of `max_items` for all that is given back.
    pub(super) fn with_given_back(self, n: usize, max_items: usize) -> Counts {
        let left = (max_items as u64).saturating_sub(self.given_back);
        let n = (n as u64).min(self.taken).min(left);
        Counts {
            taken: self.taken.saturating_sub(n),
            room: self.room.saturating_add(usize::try_from(n).unwrap_or(usize::MAX)).min(max_items),
            given_back: self.given_back.saturating_add(n),
            most_at_once: self.most_at_once.max(n),
        }
    }
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/odg/src/read/shapes_held/given_back/counts/kani_proofs.rs"]
mod kani_proofs;
