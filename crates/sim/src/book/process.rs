//! What the book keeps of one process.

use super::tally::Tally;
use crate::results::ProcessResult;
use crate::time::Ticks;

/// The figures of one process: how far its arrivals have come, told of the whole run, and what counts for the results, which begins at the end of the
/// warm-up.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ProcessRecord {
    /// The arrivals and those of them that are complete, of the whole run.
    arrived: u64,
    done: u64,
    created: u64,
    completed: u64,
    at_ends: u64,
    time: Tally,
}

impl ProcessRecord {
    /// A token arrived. `counted` says that the warm-up is over.
    pub(crate) fn created(&mut self, counted: bool) {
        self.arrived += 1;
        self.created += u64::from(counted);
    }

    /// A token reached an end event at the top level.
    pub(crate) fn at_end(&mut self, counted: bool) {
        self.at_ends += u64::from(counted);
    }

    /// The last token of an arrival ended, `spent` after the arrival.
    pub(crate) fn completed(&mut self, spent: Ticks, counted: bool) {
        self.done += 1;
        if counted {
            self.completed += 1;
            self.time.add(spent);
        }
    }

    /// The arrivals and those of them that are complete, of the whole run.
    pub(crate) fn progress(&self) -> (u64, u64) {
        (self.arrived, self.done)
    }

    /// Its results with every figure, but without the times of its activities, which the elements hold.
    pub(crate) fn result(&self) -> ProcessResult {
        let time = self.time.spread();
        ProcessResult { created: self.created, completed: self.completed, at_ends: self.at_ends, time, task_total: 0 }
    }
}
