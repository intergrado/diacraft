//! What a token keeps at an activity beside its record.

use crate::time::Ticks;

/// What a token keeps at an activity. A token has one only where an event on the edge has a time, or where it waited for a message.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::run) struct Stay {
    /// When it asked for its resources, if that was later than its coming.
    asked: Option<Ticks>,
    /// The deadlines that are still to come, the next one last.
    dues: Vec<Due>,
    /// The number of the first of all its deadlines. The others follow in the order of the events.
    first: u64,
}

/// A deadline: when it is, and which of the events with a time it belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Due {
    pub(super) at: Ticks,
    pub(super) event: u32,
}

impl Stay {
    /// The token asks for its resources at `now`.
    pub(in crate::run) fn asks(&mut self, now: Ticks) {
        self.asked = Some(now);
    }

    pub(in crate::run) fn asked(&self) -> Option<Ticks> {
        self.asked
    }

    /// Sets the deadlines, the first of which to come is the first of `dues`. `first` is the number of the deadline of the event 0.
    pub(super) fn set(&mut self, mut dues: Vec<Due>, first: u64) {
        dues.reverse();
        dues.shrink_to_fit();
        self.dues = dues;
        self.first = first;
    }

    /// The next deadline: when it is, and its number.
    pub(super) fn next(&self) -> Option<(Ticks, u64)> {
        self.dues.last().map(|due| (due.at, self.first + u64::from(due.event)))
    }

    /// Takes the next deadline out, and says which event it belongs to.
    pub(super) fn take(&mut self) -> Option<u32> {
        self.dues.pop().map(|due| due.event)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/sim/src/run/boundary/stay/tests.rs"]
mod tests;
