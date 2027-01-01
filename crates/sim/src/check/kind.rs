//! What a check can find.

use crate::model::Unsupported;

/// What a finding is, apart from its words, so that a program can tell findings apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FindingKind {
    /// Nothing starts in any process.
    NoStart,
    /// An element that the simulation does not run.
    Unsupported(Unsupported),
    /// Something that is no event to wait for stands after an event-based gateway.
    AfterEventGateway,
    /// No event catches the link that an event throws.
    LinkNotCaught,
    /// Several events catch the link that an event throws.
    LinkCaughtTwice,
    /// The probabilities after a gateway do not add up to 1.
    Probabilities,
    /// The probabilities of the events on an edge that interrupt add up to more than 1.
    EdgeProbabilities,
    /// A value outside its range.
    NotValid(Input),
    /// No token arrives anywhere.
    NoArrivals,
    /// An element gets tokens without end.
    NeverStops,
    /// The warm-up is as long as the run.
    LongWarmUp,
    /// An element that could start the process gets no tokens, while another one does.
    NoTokens,
    /// An activity has no processing time.
    NoTime,
    /// The scenario has no resources.
    NoResources,
    /// An event on an edge has no probability, no time that this level reads and nobody who sends to it.
    NeverHappens,
    /// An event waits for a message or a signal that nobody sends, while others are sent.
    NoSender,
    /// An activity needs more of a resource than there is.
    TooFew,
    /// A normal distribution whose draws are often below 0.
    OftenNegative,
    /// No way leads to an element.
    NotReached,
    /// A loop marker, which the simulation passes over.
    LoopMarker,
}

/// Which value of a scenario is outside its range.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Input {
    Arrivals,
    Interval,
    Time,
    Probability,
    Needs,
    FixedCost,
    Quantity,
    UnitCost,
    Duration,
    WarmUp,
}
