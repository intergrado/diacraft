//! The limits of the data of a file, all of it together. They are those of the read of a drawing's simulation, which the data becomes.

const MAX_SCENARIOS: usize = 64;
const MAX_ENTRIES: usize = 100_000;
const MAX_ELEMENTS: usize = 500_000;
const MAX_CALENDAR_BYTES: usize = 4 << 20;

/// How much of the limits is filled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Tally {
    scenarios: usize,
    entries: usize,
    elements: usize,
    /// The bytes of text of all calendars.
    calendars: usize,
}

impl Tally {
    /// Counts a scenario.
    ///
    /// # Errors
    /// There are too many, in words. So it is with the others.
    pub(super) fn scenario(&mut self) -> Result<(), &'static str> {
        count(&mut self.scenarios, 1, MAX_SCENARIOS, "the simulation has more than 64 scenarios")
    }

    /// Counts an entry of a scenario.
    pub(super) fn entry(&mut self) -> Result<(), &'static str> {
        count(&mut self.entries, 1, MAX_ENTRIES, "the simulation has values for more than 100,000 elements")
    }

    /// Counts an element, whatever it is.
    pub(super) fn element(&mut self) -> Result<(), &'static str> {
        count(&mut self.elements, 1, MAX_ELEMENTS, "the simulation has more than 500,000 XML elements")
    }

    /// Counts `bytes` of the text of a calendar.
    pub(super) fn calendar(&mut self, bytes: usize) -> Result<(), &'static str> {
        count(&mut self.calendars, bytes, MAX_CALENDAR_BYTES, "the calendars of the simulation have more than 4 MiB of text")
    }
}

/// Adds `more` to `held`, of which there may be `most`.
fn count(held: &mut usize, more: usize, most: usize, why: &'static str) -> Result<(), &'static str> {
    *held = held.saturating_add(more);
    if *held > most { Err(why) } else { Ok(()) }
}
