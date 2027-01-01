//! The result of one process.

use super::Spread;

/// What a run counted in a process.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProcessResult {
    /// The tokens that arrived.
    pub created: u64,
    /// Those of them of which nothing is left in the process.
    pub completed: u64,
    /// The tokens that reached an end event at the top level. More of them than arrived show a split without its join.
    pub at_ends: u64,
    /// The time from an arrival until its last token ended.
    pub time: Spread,
    /// The times of its activities without content added up, those inside its sub-processes included, in ticks.
    pub task_total: u128,
}
