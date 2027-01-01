//! The figures of an element while a run goes on.

/// How many tokens an element has seen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// Those that came to it.
    pub started: u64,
    /// Those that were done there.
    pub completed: u64,
    /// Those that are there and whose work has not started.
    pub waiting: u64,
}
