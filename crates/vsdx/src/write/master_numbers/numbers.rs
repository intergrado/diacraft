//! The new numbers of the shapes of one master, and what a number that names one of them is to say.

use std::collections::HashSet;

use super::raise::{named_after, raise_from, raised};

/// The numbers of the shapes of a master that a save raises, and by what.
pub(super) struct Numbers {
    held: HashSet<u32>,
    raise: u32,
}

impl Numbers {
    /// The numbers `held` by the shapes of a master, raised. `None` for a master that keeps its numbers, and for one that holds a number too large to be raised.
    pub(super) fn raised(held: HashSet<u32>) -> Option<Numbers> {
        let raise = raise_from(held.iter().copied().min()?)?;
        held.iter().all(|&id| raised(id, raise).is_some()).then_some(Numbers { held, raise })
    }

    /// The number to be said in place of `id`, or `None` where `id` stays: it names the same shape as before, and none where it named none.
    pub(super) fn after(&self, id: u32) -> Option<u32> {
        named_after(id, self.raise, |id| self.held.contains(&id))
    }
}
