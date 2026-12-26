//! How much of the limits the data of a file fills.

use crate::error::Unreadable;
use crate::limits::{MAX_CALENDAR_BYTES, MAX_ELEMENTS, MAX_ENTRIES, MAX_SCENARIOS};
use crate::simulation::{Parts, Scenario};

/// What one data, or several together, have of what is limited.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Tally {
    scenarios: usize,
    entries: usize,
    elements: usize,
    /// The bytes of text of all calendars.
    calendars: usize,
}

impl Tally {
    pub(super) fn of(parts: &Parts) -> Tally {
        let calendars = parts.scenarios.iter().map(Scenario::calendar_bytes).fold(0, usize::saturating_add);
        Tally { scenarios: parts.scenarios.len(), entries: parts.entries, elements: parts.elements, calendars }
    }

    /// This and `more` together.
    ///
    /// # Errors
    /// The limit that they pass.
    pub(super) fn with(self, more: Tally) -> Result<Tally, Unreadable> {
        let sum = Tally {
            scenarios: self.scenarios.saturating_add(more.scenarios),
            entries: self.entries.saturating_add(more.entries),
            elements: self.elements.saturating_add(more.elements),
            calendars: self.calendars.saturating_add(more.calendars),
        };
        let limits = [
            (sum.scenarios, MAX_SCENARIOS, Unreadable::Scenarios),
            (sum.entries, MAX_ENTRIES, Unreadable::Entries),
            (sum.elements, MAX_ELEMENTS, Unreadable::Elements),
            (sum.calendars, MAX_CALENDAR_BYTES, Unreadable::Calendars),
        ];
        match limits.into_iter().find(|(held, most, _)| held > most) {
            Some((_, _, limit)) => Err(limit),
            None => Ok(sum),
        }
    }
}
