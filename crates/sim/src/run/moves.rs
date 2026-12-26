//! The moves of tokens, for a picture of the run.

use std::collections::VecDeque;

use crate::ids::FlowId;
use crate::time::Ticks;

/// The newest moves of one step, as many as somebody asked for.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Moves {
    most: usize,
    /// In one piece whenever the run rests, so that it can be read as a slice.
    kept: VecDeque<Move>,
}

/// A token went along a sequence flow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub at: Ticks,
    pub flow: FlowId,
}

impl Moves {
    /// Keeps at most `most` moves from here on, and of those it has the newest.
    pub(super) fn keep(&mut self, most: usize) {
        self.most = most;
        self.kept.drain(..self.kept.len().saturating_sub(most));
        self.rest();
    }

    /// Forgets the moves of the last step.
    pub(super) fn clear(&mut self) {
        self.kept.clear();
    }

    pub(super) fn add(&mut self, at: Ticks, flow: FlowId) {
        if self.most == 0 {
            return;
        }
        if self.kept.len() >= self.most {
            self.kept.pop_front();
        }
        self.kept.push_back(Move { at, flow });
    }

    /// Puts the moves in one piece at the end of a step.
    pub(super) fn rest(&mut self) {
        self.kept.make_contiguous();
    }

    /// The moves, the newest last.
    pub(super) fn all(&self) -> &[Move] {
        self.kept.as_slices().0
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/run/moves/tests.rs"]
mod tests;
