//! The data made fit to stand in another file: ids that the file does not use, one entry where two elements are one there, and the `BPSimData` alone.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{RawElement, RawNode};

use super::Simulation;
use crate::schema::CALENDAR;
use crate::tree::{Element, Node};

impl Simulation {
    /// Gives each scenario and calendar whose id `taken` holds an id of its own, with `_1`, `_2` and so on after the old one. `inherits`, `result` and `validFor` follow. A
    /// scenario keeps the date of its last change, for it says the same. → whether that changed anything.
    pub fn rename_taken_ids(&mut self, taken: &dyn Fn(&str) -> bool) -> bool {
        let mut used = BTreeSet::new();
        for scenario in &self.scenarios {
            used.insert(scenario.id().to_owned());
            used.extend(scenario.elements().filter(|el| el.is(CALENDAR)).filter_map(|el| el.attr("id")).map(str::to_owned));
        }
        // Where the search for an id stopped, so that ids that differ by their numbers alone cost one search together.
        let mut last = BTreeMap::new();
        let (mut scenarios, mut calendars): (BTreeMap<String, String>, BTreeMap<String, String>) = Default::default();
        for scenario in &self.scenarios {
            let id = scenario.id();
            if !scenarios.contains_key(id)
                && let Some(new) = free_after(id, taken, &mut used, &mut last)
            {
                scenarios.insert(id.to_owned(), new);
            }
            for old in scenario.elements().filter(|el| el.is(CALENDAR)).filter_map(|el| el.attr("id")) {
                if !calendars.contains_key(old)
                    && let Some(new) = free_after(old, taken, &mut used, &mut last)
                {
                    calendars.insert(old.to_owned(), new);
                }
            }
        }
        if scenarios.is_empty() && calendars.is_empty() {
            return false;
        }
        for scenario in &mut self.scenarios {
            for name in ["id", "inherits", "result"] {
                follow(&mut scenario.shell, name, &scenarios);
            }
            for el in scenario.elements_mut() {
                if el.is(CALENDAR) {
                    follow(el, "id", &calendars);
                }
                follow_values(el, &calendars);
            }
        }
        self.refresh();
        true
    }

    /// Makes one entry of those of two elements that are one element in the other file: in each scenario that has values for `first` and for `other`, those for `other` go. → whether a
    /// scenario had different values for the two.
    pub fn join_entries(&mut self, first: &str, other: &str) -> bool {
        let mut differed = false;
        for at in 0..self.scenarios.len() {
            let Some(scenario) = self.scenarios.get_mut(at) else { continue };
            let kept: Vec<Element> = scenario.entries_of(first).map(nameless).collect();
            let gone: Vec<Element> = scenario.entries_of(other).map(nameless).collect();
            if kept.is_empty() || gone.is_empty() {
                continue;
            }
            differed |= kept != gone;
            scenario.replace_entries(|entry| (entry.attr("elementRef") != Some(other)).then_some(entry));
            let removed = gone.iter().fold(0_usize, |count, entry| count.saturating_add(entry.count()));
            self.elements = self.elements.saturating_sub(removed);
            self.entries = self.entries.saturating_sub(1);
            self.edited(at);
        }
        differed
    }

    /// The `BPSimData` alone, with its scenarios: what another file holds of the simulation. `None` when the data has none.
    pub fn into_data(self) -> Option<RawElement> {
        match self.data?.into_node(self.scenarios) {
            RawNode::Element(el) => Some(el),
            _ => None,
        }
    }
}

/// The id that `old` gets when `taken` holds it: the first of `old_1`, `old_2` and so on that is free. `used` has the ids of the data and `last` the number each search stopped at.
fn free_after(old: &str, taken: &dyn Fn(&str) -> bool, used: &mut BTreeSet<String>, last: &mut BTreeMap<String, u64>) -> Option<String> {
    if !taken(old) {
        return None;
    }
    let number = last.entry(old.to_owned()).or_insert(0);
    loop {
        *number = number.saturating_add(1);
        let id = format!("{old}_{number}");
        if !taken(&id) && used.insert(id.clone()) {
            return Some(id);
        }
    }
}

/// `entry` without what tells it apart from an entry of another element that says the same.
fn nameless(entry: &Element) -> Element {
    let mut entry = entry.clone();
    entry.remove_attr("elementRef");
    entry.remove_attr("id");
    entry
}

/// Gives the attribute `name` of `el` its new value, when `renamed` has one for it.
pub(crate) fn follow(el: &mut Element, name: &str, renamed: &BTreeMap<String, String>) {
    if let Some(new) = el.attr(name).and_then(|old| renamed.get(old)) {
        el.set_attr(name, new);
    }
}

/// Makes each value in `el` that belongs to a calendar name it by its new id.
pub(crate) fn follow_values(el: &mut Element, renamed: &BTreeMap<String, String>) {
    let mut open = vec![el];
    while let Some(el) = open.pop() {
        follow(el, "validFor", renamed);
        open.extend(el.children.iter_mut().filter_map(|node| match node {
            Node::Element(el) => Some(el),
            Node::Other(_) => None,
        }));
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/bpsim/src/simulation/outward/tests.rs"]
mod tests;
