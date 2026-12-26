//! How far a run has come.

use super::Ended;
use crate::time::Ticks;

/// What a window tells of a run while it goes on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Progress {
    /// The time on the run's clock.
    pub at: Ticks,
    /// The events worked through.
    pub events: u64,
    /// The tokens that arrived.
    pub created: u64,
    /// The arrivals of which nothing is left in a process.
    pub completed: u64,
    /// How much of the run is done, from 0 to 1, where that can be told.
    pub share: Option<f64>,
    /// How it ended, or none while it goes on.
    pub ended: Option<Ended>,
}
