//! The gateways a run knows, and the elements it does not simulate.

/// A gateway: what splits and joins the ways of tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gateway {
    /// One of its flows is taken.
    Exclusive,
    /// Every flow is taken, and tokens of all incoming flows are joined to one.
    Parallel,
    /// Each flow is taken or not, by its own probability.
    Inclusive,
    /// The first event after it decides (event-based, exclusive).
    Event,
}

/// An element that the simulation does not run. It stays in the model, so that the check can name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Unsupported {
    /// An event with several triggers.
    MultipleEvent,
    ComplexGateway,
    /// An event-based gateway that starts a process.
    StartingGateway,
    /// A task or a sub-process that runs several times at once or in a row.
    SeveralInstances,
    Transaction,
    AdHoc,
    EventSubProcess,
    Conversation,
}
