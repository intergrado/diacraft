//! When a run is at its end.

use super::queue::Event;
use super::state::State;
use super::{Ended, Limit};
use crate::limits::MAX_EVENTS;
use crate::time::Ticks;

/// The end of a run, before it comes and after.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct End {
    /// The duration of the scenario, where the level reads it.
    at: Option<Ticks>,
    how: Option<Ended>,
    /// The run has come to its duration: work still ends, and none begins.
    is_closed: bool,
    /// An arrival was due at the duration itself. It does not take place.
    has_arrival_left: bool,
    /// Nothing was left to happen, and no arrival was still to come.
    ran_empty: bool,
}

impl End {
    pub(super) fn new(at: Option<Ticks>) -> Self {
        Self { at, how: None, is_closed: false, has_arrival_left: false, ran_empty: false }
    }

    /// Ends the run, unless it has ended.
    pub(super) fn set(&mut self, how: Ended) {
        self.how.get_or_insert(how);
    }

    pub(super) fn at(&self) -> Option<Ticks> {
        self.at
    }

    pub(super) fn how(&self) -> Option<Ended> {
        self.how
    }

    pub(super) fn is_closed(&self) -> bool {
        self.is_closed
    }

    /// Whether the run ended because nothing was left to happen, before its duration if it has one.
    pub(super) fn ran_empty(&self) -> bool {
        self.ran_empty
    }
}

/// The next event, which stays in the queue. When there is none that this run still does, the run is at its end.
pub(super) fn next(state: &mut State) -> Option<(Ticks, Event)> {
    while state.end.how.is_none() {
        let Some((at, event)) = state.queue.next() else {
            state.end.ran_empty = !state.end.is_closed && !state.end.has_arrival_left;
            comes_to_duration(state);
            state.end.set(Ended::Done);
            break;
        };
        // What was made for a token that has gone on or ended does nothing, and does not move the clock.
        if let Event::Comes(visit) | Event::Ends(visit) | Event::Due(visit) = event
            && !state.live.is_on(visit)
        {
            state.queue.take();
            continue;
        }
        if state.end.at.is_some_and(|end| at > end) {
            comes_to_duration(state);
            break;
        }
        if state.end.at == Some(at) && matches!(event, Event::Arrival(_)) {
            state.queue.take();
            state.end.has_arrival_left = true;
            continue;
        }
        if state.end.at.is_none() && at >= Ticks::MOST {
            state.now = Ticks::MOST;
            state.end.set(Ended::Limit(Limit::Time));
        } else if state.events >= MAX_EVENTS {
            state.end.set(Ended::Limit(Limit::Events));
        } else {
            return Some((at, event));
        }
    }
    None
}

/// The clock goes to `at`, the time of the next event. Before the first event of the duration itself the resources close.
pub(super) fn moves_clock(state: &mut State, at: Ticks) {
    state.now = at;
    if state.end.at == Some(at) && !state.end.is_closed {
        state.end.is_closed = true;
        state.pools.close();
    }
}

/// A run with a duration lasts that long, also when everything has ended before.
fn comes_to_duration(state: &mut State) {
    if let Some(end) = state.end.at {
        state.now = end;
        state.end.set(Ended::Duration);
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/run/end/tests.rs"]
mod tests;
