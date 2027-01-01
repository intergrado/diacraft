//! One walk for all who rename: shapes that go, move and are copied, ids that become keys and keys that become ids.

mod done;
mod plan;

use super::Fate;
use crate::error::Problem;
use crate::simulation::{Simulation, parameters};
use crate::tree::Element;
use crate::value::Name;
use done::Done;
use plan::Plan;

impl Simulation {
    /// Asks `entries` for every entry of every scenario what becomes of it, and `names` for every name in a selection that is read what it is from now on. A name that gets `None` is taken out
    /// of its selection, and a selection with none left goes. The copies stand after the last entry: first the first copy of each entry, then the second. → whether anything changed.
    ///
    /// A scenario that gains or loses values loses the date of its last change. One in which only names are others keeps it, for it says the same.
    ///
    /// # Errors
    /// The copies would make the data too large to be read again. The walk ends at the entry whose copies do. Nothing has changed then, and `names` was not asked.
    pub fn rewrite(&mut self, mut entries: impl FnMut(&str) -> Fate, mut names: impl FnMut(&str) -> Option<String>) -> Result<bool, Problem> {
        let mut plans = Vec::new();
        let (mut more_elements, mut more_entries) = (0_usize, 0_usize);
        for scenario in &self.scenarios {
            let mut plan = Plan::default();
            for (element, entry) in scenario.entries() {
                let copies = plan.add(element, entries(element));
                if copies > 0 {
                    more_elements = more_elements.saturating_add(entry.count().saturating_mul(copies));
                    more_entries = more_entries.saturating_add(copies);
                    // Asked at each entry and not at the end: the names of all the copies could be more than the memory holds.
                    self.room_for(more_elements, more_entries)?;
                }
            }
            plans.push(plan);
        }
        let mut changed = false;
        for (at, plan) in plans.into_iter().enumerate() {
            changed |= self.follow(at, plan, &mut names);
        }
        if changed {
            self.refresh();
        }
        Ok(changed)
    }

    /// Does what `plan` says to the entries of the scenario `at`. → whether that changed anything.
    fn follow(&mut self, at: usize, plan: Plan, names: &mut impl FnMut(&str) -> Option<String>) -> bool {
        let Some(scenario) = self.scenarios.get_mut(at) else { return false };
        if !plan.changes && !scenario.entries().any(|(_, entry)| parameters(entry, Name::Needs.place()).next().is_some()) {
            return false;
        }
        let mut done = Done::default();
        let mut turns = plan.entries.into_iter();
        scenario.replace_entries(|entry| {
            let (name, copies) = turns.next()?;
            done.entry(entry, name, copies, names)
        });
        let copies: Vec<Element> = done.copies.into_iter().flatten().collect();
        let made = copies.iter().fold(0_usize, |count, copy| count.saturating_add(copy.count()));
        let more = copies.len();
        if more > 0 {
            scenario.append_entries(copies);
        }
        self.elements = self.elements.saturating_add(made).saturating_sub(done.elements);
        self.entries = self.entries.saturating_add(more).saturating_sub(done.entries);
        if plan.moves || done.emptied {
            self.edited(at);
        }
        plan.changes || done.renamed || done.emptied
    }
}
