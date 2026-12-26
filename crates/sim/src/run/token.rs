//! A token: what moves through a process.

use super::inclusive::Spot;
use super::slots::Place;
use crate::ids::{FlowId, NodeId};
use crate::time::Ticks;

/// One token of a run. A run holds up to a million, so a record is small: a test holds it to 56 bytes with its place.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Token {
    /// The element that it is at or on its way to.
    pub(super) node: NodeId,
    /// The instance that it lives in.
    pub(super) scope: Place,
    /// When it came to the element.
    pub(super) came: Ticks,
    /// The number of the event in which it came. Of two tokens at an element the one with the lower number came first.
    pub(super) number: u32,
    pub(super) doing: Doing,
    /// What it keeps at an activity beside this record. Few keep anything.
    pub(super) stay: Option<Place>,
    /// The tokens before and after it in the list of its instance.
    pub(super) before: Option<Place>,
    pub(super) after: Option<Place>,
}

/// What a token does at its element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Doing {
    /// It is on its way there, along a flow or from where an instance begins.
    Comes(Option<FlowId>),
    /// It stays at an event until that happens.
    Stays,
    /// It waits at an event for a message or a signal.
    Waits,
    /// It waits at an event gateway for the first event. Of those with a time the first one due follows on this flow.
    Races(Option<FlowId>),
    /// It is in an activity that waits for its message, and whose work will take this long.
    Receives { takes: Ticks },
    /// It is in an activity whose work has not begun and will take this long.
    Asks { takes: Ticks },
    /// Its activity works.
    Works,
    /// It waits for the instance of the sub-process that it began.
    Inside(Place),
    /// It waits at a join, before the next token that came by the same flow.
    Joins { next: Option<Place> },
}

impl Token {
    /// Where its paths begin: on the flow that it is on, else at its element.
    pub(super) fn spot(&self) -> Spot {
        if let Doing::Comes(Some(flow)) = self.doing { Spot::Flow(flow) } else { Spot::Node(self.node) }
    }

    /// Whether it is at its element and has not begun there what it came for.
    pub(super) fn is_waiting(&self) -> bool {
        match self.doing {
            Doing::Waits | Doing::Races(_) | Doing::Receives { .. } | Doing::Asks { .. } | Doing::Joins { .. } => true,
            Doing::Comes(_) | Doing::Stays | Doing::Works | Doing::Inside(_) => false,
        }
    }
}
