//! The edits. Each changes its own value, keeps everything else at its place and says whether anything changed. A refused one changes nothing.

mod carry;
mod copy;
mod fate;
mod rewrite;
mod scenarios;
mod settings;
mod units;

pub use carry::Taken;
pub use fate::Fate;
pub use settings::Changes;

use crate::error::Problem;
use crate::limits::{MAX_ELEMENTS, MAX_ENTRIES};
use crate::simulation::{AVAILABILITY, Change, Place, Simulation};
use crate::tree::Element;
use crate::value::{Name, Value};

/// How many elements a new value needs around it at the most: its parameter, its group and its entry.
const AROUND: usize = 3;

impl Simulation {
    /// Gives `element` the value in the scenario. → whether that changed anything.
    ///
    /// # Errors
    /// The scenario is not there or holds results, the value breaks a rule, or the data would pass a limit.
    pub fn set(&mut self, scenario: &str, element: &str, value: &Value) -> Result<bool, Problem> {
        let at = self.editable(scenario)?;
        if let Some(fault) = value.fault() {
            return Err(fault);
        }
        let name = value.name();
        let hidden = name == Name::Quantity && self.available(at, element) == Some(false);
        let old = if hidden { Some(Value::Quantity(0)) } else { self.stated(at, element, name) };
        if old.as_ref() == Some(value) {
            return Ok(false);
        }
        self.room_for(value.write("").count().saturating_add(AROUND), usize::from(self.is_new(at, element)))?;
        self.put(at, element, name.place(), &|prefix| value.write(prefix));
        if hidden {
            // A resource that is not there has the quantity 0, whatever its quantity says.
            self.take(at, element, AVAILABILITY);
        }
        self.edited(at);
        Ok(true)
    }

    /// Takes the scenario's own value `name` of `element` out, read or not. → whether there was one.
    ///
    /// # Errors
    /// The scenario is not there or holds results.
    pub fn clear(&mut self, scenario: &str, element: &str, name: Name) -> Result<bool, Problem> {
        let at = self.editable(scenario)?;
        let hidden = name == Name::Quantity && self.available(at, element) == Some(false) && self.take(at, element, AVAILABILITY);
        let gone = self.take(at, element, name.place()) || hidden;
        if gone {
            self.edited(at);
        }
        Ok(gone)
    }

    /// Whether the scenario `at` has no entry for `element`.
    pub(crate) fn is_new(&self, at: usize, element: &str) -> bool {
        self.scenarios.get(at).is_none_or(|scenario| scenario.entries_of(element).next().is_none())
    }

    /// Refuses an edit that adds so much that the data could not be read again.
    pub(crate) fn room_for(&self, elements: usize, entries: usize) -> Result<(), Problem> {
        let fits = self.elements.saturating_add(elements) <= MAX_ELEMENTS && self.entries.saturating_add(entries) <= MAX_ENTRIES;
        if fits { Ok(()) } else { Err(Problem::TooLarge) }
    }

    /// Puts a value into the scenario `at` and counts what it added.
    pub(crate) fn put(&mut self, at: usize, element: &str, place: Place, make: &dyn Fn(&str) -> Element) {
        let new = usize::from(self.is_new(at, element));
        let change = self.scenarios.get_mut(at).map(|scenario| scenario.put(element, place, make)).unwrap_or_default();
        self.count(change);
        self.entries = self.entries.saturating_add(new);
    }

    /// Takes a value out of the scenario `at`. → whether there was one.
    pub(crate) fn take(&mut self, at: usize, element: &str, place: Place) -> bool {
        let (removed, entries) = self.scenarios.get_mut(at).map(|scenario| scenario.take(element, place)).unwrap_or_default();
        self.count(Change { added: 0, removed });
        self.entries = self.entries.saturating_sub(entries);
        removed > 0
    }

    pub(crate) fn count(&mut self, change: Change) {
        self.elements = self.elements.saturating_add(change.added).saturating_sub(change.removed);
    }
}
