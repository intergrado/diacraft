//! How much a simulation looks at.

/// The level of a simulation. Each reads its own values and those of the levels before it, and never one of a later level.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    /// Process validation: does every token find a way and end? It reads arrivals and probabilities, and every time is 0.
    Validation,
    /// Time analysis: how long tokens take while nobody has to wait for anybody. It adds arrival intervals and times.
    Time,
    /// Resource analysis: what scarce resources do to it, and what it costs. It adds resources, needs and costs.
    Resources,
}
