//! The queue at one resource.

use std::collections::VecDeque;

use super::Ticket;
use super::request::Requests;
use crate::tally;

/// The requests that wait at one resource, in the order of asking.
///
/// A request that leaves from the middle is only marked, for nothing is searched here. Its place goes when it comes to the head, or when more than
/// half of the places are such. So each place comes and goes once, and the queue is never longer than twice those who wait in it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Queue {
    /// The first of them is always of a request that waits.
    places: VecDeque<Place>,
    /// How many of `places` are of requests that wait no more.
    gone: usize,
}

/// A place in a queue. The number is that of the request, for a ticket is used again by other tokens. Of two places the one with the lower number
/// asked first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Place {
    pub(super) number: u64,
    pub(super) ticket: Ticket,
}

impl Queue {
    /// Who has waited longest.
    pub(super) fn first(&self) -> Option<Place> {
        self.places.front().copied()
    }

    /// `place` is of a request that asked after all that are here.
    pub(super) fn join(&mut self, place: Place) {
        tally::step();
        self.places.push_back(place);
    }

    /// One of those here waits no more, as `requests` already say.
    pub(super) fn one_left(&mut self, requests: &Requests) {
        self.gone += 1;
        while self.places.front().is_some_and(|place| !requests.waits(*place)) {
            tally::step();
            self.places.pop_front();
            self.gone = self.gone.saturating_sub(1);
        }
        if self.gone > self.places.len() / 2 {
            self.places.retain(|place| {
                tally::step();
                requests.waits(*place)
            });
            self.gone = 0;
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/pools/queue/tests.rs"]
mod tests;
