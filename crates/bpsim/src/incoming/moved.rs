//! The data of a file in the names of the drawing: each entry under the key of its shape, and what an activity needs as a drawing says it.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::Activity;
use crate::edit::Fate;
use crate::error::Problem;
use crate::key::Key;
use crate::needs::{Need, Needs, ROLE, numbered};
use crate::simulation::{Scenario, Simulation, normal, parameters};
use crate::value::Name;

/// What an activity needs in a scenario, both by their places.
struct Worked {
    scenario: usize,
    activity: usize,
    needs: Needs,
}

/// What the selections of one scenario ask for, by the place of the activity and that of the asker in it. `None` for a selection that is not read.
type Asked = BTreeMap<usize, BTreeMap<usize, Option<Vec<Need>>>>;

impl Simulation {
    /// Asks `entries` for every entry of a file's data what becomes of it, and gives each resource in a selection the key of the number that `resource` has for its name. What the
    /// selections for one of `activities` ask for together is written on each of its shapes as [`Simulation::set_needs`] does it, in every scenario in which that can be worked out. In any
    /// other the selections stay as they are. A scenario of the file keeps the date of its last change as long as it gains and loses no value.
    ///
    /// → the names in selections that `resource` does not know and that a drawing would take for one of its own resources. They are taken out.
    ///
    /// # Errors
    /// The data would pass a limit. What is left in it then is of no use.
    pub fn move_in(
        &mut self,
        activities: &[Activity],
        resource: &dyn Fn(&str) -> Option<u32>,
        entries: impl FnMut(&str) -> Fate,
    ) -> Result<BTreeSet<String>, Problem> {
        let worked = self.worked(activities, resource);
        let mut written = 0_usize;
        for (of, activity) in worked.iter().filter_map(|of| Some((of, activities.get(of.activity)?))) {
            for name in activity.askers.iter().flat_map(|(_, names)| names) {
                self.take(of.scenario, name, Name::Needs.place());
            }
            written = written.saturating_add(activity.shapes.len());
        }
        self.room_for(written.saturating_mul(ROLE), written)?;
        let mut strange = BTreeSet::new();
        self.rewrite(entries, |name| match resource(name) {
            Some(number) => Some(Key::Resource(number).to_string()),
            None if Key::resource(name).is_some() => {
                strange.insert(name.to_owned());
                None
            }
            None => Some(name.to_owned()),
        })?;
        for (of, activity) in worked.iter().filter_map(|of| Some((of, activities.get(of.activity)?))) {
            for shape in &activity.shapes {
                self.write_needs(of.scenario, *shape, Some(&of.needs), &activity.responsible)?;
            }
        }
        self.refresh();
        Ok(strange)
    }

    /// What those of `activities` that are drawn need in each scenario that asks for something for them itself. A scenario stands after those it inherits from, for it says how it differs
    /// from them. One that holds results is left as it is.
    fn worked(&self, activities: &[Activity], resource: &dyn Fn(&str) -> Option<u32>) -> Vec<Worked> {
        let mut askers: HashMap<&str, (usize, usize)> = HashMap::new();
        for (at, activity) in activities.iter().enumerate().filter(|(_, activity)| !activity.shapes.is_empty()) {
            for (asker, (_, names)) in activity.askers.iter().enumerate() {
                askers.extend(names.iter().map(|name| (name.as_str(), (at, asker))));
            }
        }
        let asked: Vec<Asked> = self.scenarios.iter().map(|scenario| asked_in(scenario, &askers, resource)).collect();
        let mut worked = Vec::new();
        for (scenario, _) in self.scenarios().iter().enumerate().filter(|(_, head)| head.output_of.is_none()) {
            for activity in asked.get(scenario).into_iter().flat_map(BTreeMap::keys).copied() {
                // Of each asker the selection counts that the scenario has itself, else the one of the first that it inherits from and that has one.
                let mut all: BTreeMap<usize, Option<Vec<Need>>> = BTreeMap::new();
                for of in self.chain(scenario).filter_map(|holder| asked.get(holder)?.get(&activity)) {
                    for (asker, needs) in of {
                        all.entry(*asker).or_insert_with(|| needs.clone());
                    }
                }
                if let Some(needs) = activities.get(activity).and_then(|activity| activity.needs(&all)) {
                    worked.push(Worked { scenario, activity, needs });
                }
            }
        }
        worked.sort_by_cached_key(|of| self.chain(of.scenario).count());
        worked
    }
}

/// What the selections of `scenario` ask for on `askers`, whose names are those of the file.
fn asked_in(scenario: &Scenario, askers: &HashMap<&str, (usize, usize)>, resource: &dyn Fn(&str) -> Option<u32>) -> Asked {
    let mut asked = Asked::new();
    for (element, entry) in scenario.entries() {
        let Some((activity, asker)) = askers.get(element) else { continue };
        if let Some(value) = parameters(entry, Name::Needs.place()).filter_map(normal).next_back() {
            asked.entry(*activity).or_default().insert(*asker, numbered(value, resource));
        }
    }
    asked
}
