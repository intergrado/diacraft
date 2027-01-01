//! The events that the same happened to, each with a trigger, for the one sentence that says so.

use super::super::event_type::MAX_NAME_SHOWN;
use crate::text::shown;

/// How many events, and which triggers they had.
#[derive(Clone, Debug, Default)]
pub(super) struct Count {
    events: usize,
    /// The first of the triggers.
    trigger: String,
    /// Whether another event had another one.
    mixed: bool,
}

impl Count {
    /// Counts an event with `trigger`.
    pub(super) fn add(&mut self, trigger: &str) {
        let name = shown(trigger, MAX_NAME_SHOWN);
        if self.events == 0 {
            self.trigger = name;
        } else {
            self.mixed |= !self.trigger.eq_ignore_ascii_case(&name);
        }
        self.events = self.events.saturating_add(1);
    }

    /// Adds what `other` counted.
    pub(super) fn merge(&mut self, other: &Count) {
        if other.events == 0 {
            return;
        }
        self.add(&other.trigger);
        self.events = self.events.saturating_add(other.events.saturating_sub(1));
        self.mixed |= other.mixed;
    }

    /// The sentence `one` says of the trigger, with how many events where there are several, or `several` where their triggers differ. `None` where nothing was counted.
    pub(super) fn note(&self, one: fn(&str) -> String, several: impl Fn(usize) -> String) -> Option<String> {
        match self.events {
            0 => None,
            1 => Some(one(&self.trigger)),
            events if self.mixed => Some(several(events)),
            events => Some(format!("{} ({events} events)", one(&self.trigger))),
        }
    }
}
