//! What the tokens of one case share: its messages, and who of them waits for one.

mod line;

use std::collections::BTreeMap;

use crate::ids::NodeId;
use line::Line;

/// The cases of a run. A case is one arrival and all that comes of it, in any process. Messages and signals never leave it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Cases {
    /// What is left of each case: its instances of processes, and the elements whose messages are under way.
    left: Vec<u32>,
    /// How many cases are over.
    over: u64,
    /// The messages and signals that came to an element before a token did, by the case and the element. No count is 0.
    kept: BTreeMap<(u32, NodeId), u32>,
    /// The tokens that wait for a message or a signal: at the event or the receive task, or at an event gateway before it.
    pub(super) waiting: Line,
    /// The tokens in the activities whose edge has an event that a message or a signal makes happen.
    pub(super) inside: Line,
}

impl Cases {
    /// A new case, of which nothing is there yet.
    pub(super) fn begin(&mut self) -> u32 {
        self.left.push(0);
        // A case takes a token, and a run makes far fewer than this counts.
        u32::try_from(self.left.len() - 1).unwrap_or(u32::MAX)
    }

    /// `case` has one more instance or message.
    pub(super) fn hold(&mut self, case: u32) {
        if let Some(left) = self.left.get_mut(case as usize) {
            *left += 1;
        }
    }

    /// One instance or message of `case` is over. With the last one goes what is kept for its tokens.
    pub(super) fn let_go(&mut self, case: u32) {
        let Some(left) = self.left.get_mut(case as usize) else { return };
        *left = left.saturating_sub(1);
        if *left == 0 {
            self.over += 1;
            self.kept.extract_if((case, NodeId(0))..=(case, NodeId(u32::MAX)), |_, _| true).for_each(drop);
        }
    }

    /// How many cases are over.
    pub(super) fn over(&self) -> u64 {
        self.over
    }

    /// Keeps a message or a signal for the next token of `case` that comes to `node`.
    pub(super) fn keep(&mut self, case: u32, node: NodeId) {
        *self.kept.entry((case, node)).or_default() += 1;
    }

    /// Takes one message or signal that was kept for a token of `case` at `node`, and says whether there was one.
    pub(super) fn take(&mut self, case: u32, node: NodeId) -> bool {
        let Some(count) = self.kept.get_mut(&(case, node)) else { return false };
        *count -= 1;
        if *count == 0 {
            self.kept.remove(&(case, node));
        }
        true
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/run/cases/tests.rs"]
mod tests;
