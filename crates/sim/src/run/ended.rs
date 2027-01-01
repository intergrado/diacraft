//! How a run ended.

/// What ended a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ended {
    /// Nothing was left to happen.
    Done,
    /// It came to the scenario's duration.
    Duration,
    /// [`Run::stop`](crate::Run::stop) ended it.
    Stopped,
    /// It came to a limit of the engine.
    Limit(Limit),
}

/// The limits that end a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Limit {
    /// [`MAX_TOKENS`](crate::limits::MAX_TOKENS).
    Tokens,
    /// [`MAX_EVENTS`](crate::limits::MAX_EVENTS).
    Events,
    /// [`Ticks::MOST`](crate::Ticks::MOST).
    Time,
}
