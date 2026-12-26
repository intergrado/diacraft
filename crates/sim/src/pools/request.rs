//! The requests of the tokens that wait for resources or hold some.

use std::ops::Range;

use super::Ticket;
use super::queue::Place;
use crate::ids::NodeId;

/// The open requests, each at the place of its ticket. The run keeps its tokens in a list and uses a place again, so this list is as long as that
/// one.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Requests(Vec<Option<Request>>);

/// What a token asked for at one activity.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Request {
    /// How many requests there were before it. No other request gets the same number.
    pub(super) number: u64,
    /// The activity, whose needs it has.
    pub(super) node: NodeId,
    /// Which of these needs it holds: none while it waits, then all or one of them.
    pub(super) holds: Range<usize>,
}

impl Requests {
    pub(super) fn of(&self, ticket: Ticket) -> Option<&Request> {
        self.0.get(at(ticket)).and_then(Option::as_ref)
    }

    pub(super) fn of_mut(&mut self, ticket: Ticket) -> Option<&mut Request> {
        self.0.get_mut(at(ticket)).and_then(Option::as_mut)
    }

    pub(super) fn open(&mut self, ticket: Ticket, request: Request) {
        let at = at(ticket);
        if self.0.len() <= at {
            self.0.resize(at.saturating_add(1), None);
        }
        if let Some(open) = self.0.get_mut(at) {
            *open = Some(request);
        }
    }

    pub(super) fn close(&mut self, ticket: Ticket) -> Option<Request> {
        self.0.get_mut(at(ticket)).and_then(Option::take)
    }

    /// Whether the request with this place in a queue still waits. The ticket may be another token's, whose request has another number.
    pub(super) fn waits(&self, place: Place) -> bool {
        self.of(place.ticket).is_some_and(|request| request.number == place.number && request.holds.is_empty())
    }
}

fn at(ticket: Ticket) -> usize {
    ticket.0 as usize
}
