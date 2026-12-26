//! What linked data does to the triggers of events, counted for the sentences that say so: the triggers that the events' types lack, and the kept ones that come back.

mod count;

use super::event_type::{no_trigger, trigger_back};
use count::Count;

/// The events whose type lacks a trigger that linked data gave them, or had before the type it gave them, and those that have their kept trigger again.
#[derive(Clone, Debug, Default)]
pub(crate) struct TriggerNotes {
    lacked: Count,
    back: Count,
}

impl TriggerNotes {
    /// Counts an event whose type lacks `trigger`.
    pub(super) fn lacked(&mut self, trigger: &str) {
        self.lacked.add(trigger);
    }

    /// Counts an event that has its kept trigger `trigger` again.
    pub(super) fn back(&mut self, trigger: &str) {
        self.back.add(trigger);
    }

    /// Adds what `other` counted.
    pub(crate) fn merge(&mut self, other: &TriggerNotes) {
        self.lacked.merge(&other.lacked);
        self.back.merge(&other.back);
    }

    /// Each sentence once, with how many events it is said of.
    pub(crate) fn notes(&self) -> impl Iterator<Item = String> {
        let lacked = self.lacked.note(no_trigger, |events| {
            format!(crate::said!("{events} events have a trigger that their type does not have. Their trigger is now None."), events = &events)
        });
        let back = self.back.note(trigger_back, |events| format!(crate::said!("{events} events have their trigger again."), events = &events));
        lacked.into_iter().chain(back)
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/hooks/bpmn/trigger_notes/tests.rs"]
mod tests;
