//! What an element is.

use super::{Gateway, Trigger, Unsupported};
use crate::ids::NodeId;

/// The kind of an element, with what its kind alone has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A start event.
    Start(Trigger),
    /// An intermediate event that waits for something.
    Catch(Trigger),
    /// An intermediate event that tells something.
    Throw(Trigger),
    /// An end event.
    End(Trigger),
    /// An event on the edge of the activity or sub-process `on`, in the same scope as that one.
    Boundary {
        on: NodeId,
        trigger: Trigger,
        interrupts: bool,
    },
    /// A task, a reusable sub-process, or a sub-process that shows no content: work with one time of its own.
    Activity(Activity),
    /// An embedded sub-process: its content is simulated inside it.
    SubProcess(Activity),
    Gateway(Gateway),
    Unsupported(Unsupported),
}

/// What an activity does beside its work.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Activity {
    /// It waits for a message before it starts: a receive task.
    pub receives: bool,
    /// It has the loop marker.
    pub repeats: bool,
}

impl Kind {
    /// The kind as it stands in a sentence, with its article.
    pub(crate) fn words(&self) -> &'static str {
        match self {
            Self::Start(_) => "a start event",
            Self::Catch(_) | Self::Throw(_) => "an intermediate event",
            Self::End(_) => "an end event",
            Self::Boundary { .. } => "an event on an edge",
            Self::Activity(_) => "an activity",
            Self::SubProcess(_) => "a sub-process",
            Self::Gateway(Gateway::Exclusive) => "an exclusive gateway",
            Self::Gateway(Gateway::Parallel) => "a parallel gateway",
            Self::Gateway(Gateway::Inclusive) => "an inclusive gateway",
            Self::Gateway(Gateway::Event) => "an event-based gateway",
            Self::Unsupported(Unsupported::MultipleEvent) => "an event with several triggers",
            Self::Unsupported(Unsupported::ComplexGateway) => "a complex gateway",
            Self::Unsupported(Unsupported::StartingGateway) => "an event-based gateway that starts a process",
            Self::Unsupported(Unsupported::SeveralInstances) => "an activity with several instances",
            Self::Unsupported(Unsupported::Transaction) => "a transaction",
            Self::Unsupported(Unsupported::AdHoc) => "an ad hoc sub-process",
            Self::Unsupported(Unsupported::EventSubProcess) => "an event sub-process",
            Self::Unsupported(Unsupported::Conversation) => "a conversation",
        }
    }

    /// What an event tells when a token leaves it or ends in it, if it is an event that tells something.
    pub(crate) fn thrown(&self) -> Option<&Trigger> {
        match self {
            Self::Throw(trigger) | Self::End(trigger) => Some(trigger),
            _ => None,
        }
    }

    /// Whether other elements may stand in it: a sub-process, of a kind that runs or not.
    pub(crate) fn holds_elements(&self) -> bool {
        use Unsupported::{AdHoc, EventSubProcess, SeveralInstances, Transaction};
        matches!(self, Self::SubProcess(_) | Self::Unsupported(SeveralInstances | Transaction | AdHoc | EventSubProcess))
    }

    /// Whether an event may stand on its edge: an activity, of a kind that runs or not.
    pub(crate) fn has_edge(&self) -> bool {
        self.is_work() || self.holds_elements()
    }

    /// Whether it is an activity that runs, with content or without.
    pub(crate) fn is_work(&self) -> bool {
        matches!(self, Self::Activity(_) | Self::SubProcess(_))
    }
}
