//! A scenario comes and goes.

use std::collections::BTreeSet;

use diacraft_sim::Level;

use crate::error::Problem;
use crate::limits::{MAX_CALENDAR_BYTES, MAX_SCENARIOS};
use crate::schema::SCENARIO_PARAMETERS;
use crate::simulation::{Change, Data, Scenario, Simulation};
use crate::tree::{Element, is_blank_raw};

/// The program that makes the scenario.
const VENDOR: &str = "DiaCraft";

impl Simulation {
    /// Adds a scenario after the last, empty or as a full copy of `copy_of`. Without a name it gets the first free of "Scenario 1", "Scenario 2" and so on. A copy has the values and the
    /// settings that its source inherits as its own. → the id of the new scenario.
    ///
    /// # Errors
    /// There are 64 scenarios, the name is taken or breaks a rule, the source is not there or holds results, or the copy would make the data too large to be read again.
    pub fn add_scenario(&mut self, name: Option<&str>, copy_of: Option<&str>) -> Result<String, Problem> {
        if self.scenarios.len() >= MAX_SCENARIOS {
            return Err(Problem::TooManyScenarios);
        }
        let source = copy_of.map(|id| self.editable(id)).transpose()?;
        let name = match name {
            Some(name) => {
                self.judge_name(name, None)?;
                name.to_owned()
            }
            None => self.free_name(),
        };
        let id = self.free_id();
        let made = match source {
            Some(at) => self.copied(at, &id, &name)?,
            None => self.empty(&id, &name),
        };
        let (elements, entries) = (made.count(), made.entry_count());
        self.room_for(elements, entries)?;
        let copied = made.calendar_bytes();
        if copied > 0 && self.scenarios.iter().map(Scenario::calendar_bytes).fold(copied, usize::saturating_add) > MAX_CALENDAR_BYTES {
            return Err(Problem::TooLarge);
        }
        let own = self.own.clone();
        self.data.get_or_insert_with(|| Box::new(Data::made(&own)));
        self.scenarios.push(made);
        self.count(Change { added: elements, removed: 0 });
        self.entries = self.entries.saturating_add(entries);
        self.refresh();
        Ok(id)
    }

    /// Takes a scenario out, and with it those that hold the results of its runs. → whether there was anything to take out, which is always so.
    ///
    /// # Errors
    /// The scenario is not there, or another one takes values from it.
    pub fn delete_scenario(&mut self, scenario: &str) -> Result<bool, Problem> {
        let at = self.find(scenario).ok_or_else(|| Problem::NoScenario(scenario.to_owned()))?;
        let goes: Vec<bool> =
            self.scenarios().iter().enumerate().map(|(other, head)| other == at || head.output_of.as_deref() == Some(scenario)).collect();
        // Two scenarios that inherit from each other would keep each other for ever, so one that this one takes values from does not count.
        let mut held: Vec<bool> = goes.clone();
        for above in self.chain(at) {
            if let Some(held) = held.get_mut(above) {
                *held = true;
            }
        }
        for (other, _) in held.iter().enumerate().filter(|(_, held)| !**held) {
            let parent = self.chain(other).nth(1);
            if parent.and_then(|parent| goes.get(parent)) == Some(&true) {
                let name = |at: usize| self.scenarios().get(at).map(|head| head.name.clone()).unwrap_or_default();
                return Err(Problem::Inherited { name: name(parent.unwrap_or(at)), by: name(other) });
            }
        }
        let mut lead = Vec::new();
        let mut left = Vec::new();
        for (mut scenario, goes) in std::mem::take(&mut self.scenarios).into_iter().zip(goes) {
            // What stands before a scenario is not its own: it stays, before the next one.
            lead.append(&mut scenario.lead);
            if goes {
                self.elements = self.elements.saturating_sub(scenario.count());
                self.entries = self.entries.saturating_sub(scenario.entry_count());
            } else {
                scenario.lead = std::mem::take(&mut lead);
                left.push(scenario);
            }
        }
        self.scenarios = left;
        if let Some(data) = &mut self.data {
            lead.append(&mut data.trail);
            data.trail = lead;
        }
        if self.scenarios.is_empty() {
            self.close();
        }
        self.refresh();
        Ok(true)
    }

    /// Takes the `BPSimData` out, which has no scenario left. One that hides another stays, for the other would be read from then on.
    fn close(&mut self) {
        if self.data.as_ref().is_some_and(|data| data.hides_another) {
            return;
        }
        self.data = None;
        (self.elements, self.entries) = (0, 0);
        let (before, after) = &mut self.beside;
        before.append(after);
        if before.iter().all(is_blank_raw) {
            before.clear();
        }
    }

    /// A scenario with no value.
    fn empty(&self, id: &str, name: &str) -> Scenario {
        let made = Data::made(&self.own);
        let data = self.data.as_deref().unwrap_or(&made);
        let prefix = data.shell.prefix();
        let parameters = Element::new(prefix, SCENARIO_PARAMETERS, &[("seed", "1"), ("baseTimeUnit", "min"), ("baseCurrencyUnit", "USD")]);
        let el = Element::new(prefix, "Scenario", &[("id", id), ("name", name), ("vendor", VENDOR)]).with(parameters);
        let mut scenario = Scenario::new(Vec::new(), el, data.own_bound);
        scenario.state_level(Level::Validation, &self.own);
        scenario
    }

    /// The first of "Scenario 1", "Scenario 2" and so on that no scenario has as its name.
    fn free_name(&self) -> String {
        let taken: BTreeSet<String> = self.scenarios().iter().map(|head| head.name.to_lowercase()).collect();
        first_free("Scenario ", |name| !taken.contains(&name.to_lowercase()))
    }

    /// The first of `S1`, `S2` and so on that nothing in the data has as its id.
    fn free_id(&self) -> String {
        let taken = self.ids();
        first_free("S", |id| !taken.contains(id))
    }

    /// Every id of the data: they are those of one XML file, so none comes twice.
    pub(super) fn ids(&self) -> BTreeSet<&str> {
        let inside = self.scenarios.iter().flat_map(|scenario| scenario.elements().filter_map(|el| el.attr("id")));
        self.scenarios.iter().map(Scenario::id).chain(inside).collect()
    }
}

/// `start` with the first number from 1 that makes it `free`. Every number that does not is one of a thing that is there, so the search ends.
fn first_free(start: &str, free: impl Fn(&str) -> bool) -> String {
    (1_u64..).map(|number| format!("{start}{number}")).find(|text| free(text)).unwrap_or_default()
}
