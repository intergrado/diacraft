//! A full copy of a scenario: what the source inherits is written into it.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use diacraft_sim::TimeUnit;

use super::units::{keep_meaning, name_unit};
use crate::error::Problem;
use crate::names::{Space, prefixed};
use crate::schema::{CALENDAR, ENTRY_ORDER, SCENARIO_ORDER, SCENARIO_PARAMETERS, order_of};
use crate::settings::is_stated;
use crate::simulation::{AVAILABILITY, Place, Scenario, Simulation, insert, is_value, normal, parameters, selection};
use crate::tree::{Element, Node};
use crate::value::{Name, Value, truth};

/// What the copy's own attributes are not: they say something of the source alone.
const NOT_COPIED: [&str; 4] = ["inherits", "result", "created", "modified"];

impl Simulation {
    /// A copy of the scenario `at` with this id and this name. It inherits from none and gives every value that the source gives.
    pub(super) fn copied(&self, at: usize, id: &str, name: &str) -> Result<Scenario, Problem> {
        let Some(source) = self.scenarios.get(at) else { return Err(Problem::NoScenario(id.to_owned())) };
        let mut copy = source.clone();
        copy.lead.clear();
        let unit = self.unit(at);
        for above in self.chain(at).skip(1) {
            if let Some(scenario) = self.scenarios.get(above) {
                self.adopt_prefixes(&mut copy, scenario);
                take_over(&mut copy, scenario, self.unit(above), unit);
            }
        }
        for name in NOT_COPIED {
            copy.shell.remove_attr(name);
        }
        copy.shell.set_attr("id", id);
        copy.shell.set_attr("name", name);
        self.rename_ids(&mut copy, id);
        copy.state_level(source.level(), &self.own);
        Ok(copy)
    }

    /// Declares on `copy` the prefixes that `above` declares for itself, for its content is put into the copy. One that stands for something in the copy already keeps its meaning.
    pub(super) fn adopt_prefixes(&self, copy: &mut Scenario, above: &Scenario) {
        let known = |name: &str, copy: &Scenario| {
            let data = self.data.as_ref().is_some_and(|data| data.shell.attrs.get(name).is_some());
            data || copy.shell.attrs.get(name).is_some() || name == declaration(copy.shell.prefix()) || name == declaration(&self.own)
        };
        for (name, uri) in above.shell.attrs.iter().filter(|(name, _)| *name == "xmlns" || name.starts_with("xmlns:")) {
            if !known(name, copy) {
                copy.shell.attrs.push(name, uri);
            }
        }
    }

    /// Gives the calendars of `copy` ids of their own, which its values follow, and takes the ids of its entries out: nothing names them. `new` is the id of the copy itself.
    fn rename_ids(&self, copy: &mut Scenario, new: &str) {
        let mut taken: BTreeSet<String> = self.ids().into_iter().map(str::to_owned).collect();
        taken.insert(new.to_owned());
        let mut renamed: BTreeMap<String, String> = BTreeMap::new();
        // Where the search for an id stopped, so that ids that differ by their numbers alone cost one search together.
        let mut last: BTreeMap<String, u64> = BTreeMap::new();
        for calendar in copy.elements_mut().filter(|el| el.is(CALENDAR)) {
            let Some(old) = calendar.attr("id").map(str::to_owned) else { continue };
            let number = last.entry(old.clone()).or_insert(0);
            let id = loop {
                *number = number.saturating_add(1);
                let id = format!("{old}_{number}");
                if taken.insert(id.clone()) {
                    break id;
                }
            };
            calendar.set_attr("id", &id);
            renamed.entry(old).or_insert(id);
        }
        copy.replace_entries(|mut entry| {
            entry.remove_attr("id");
            follow_calendars(&mut entry, &renamed);
            Some(entry)
        });
        for own in copy.elements_mut().filter(|el| el.is(SCENARIO_PARAMETERS)) {
            follow_calendars(own, &renamed);
        }
    }
}

/// Puts into `copy` what `above`, a scenario it takes values from, has and it has not. `from` is the unit of `above` and `to` that of the copy.
fn take_over(copy: &mut Scenario, above: &Scenario, from: TimeUnit, to: TimeUnit) {
    let prefix = copy.shell.prefix().to_owned();
    if let Some(theirs) = above.parameters() {
        let mut theirs = theirs.clone();
        name_unit(&mut theirs, from);
        if let (Some(own), _) = copy.parameters_mut() {
            take_over_parameters(own, spelled(theirs, &prefix));
        }
    }
    let known: BTreeSet<String> = copy.elements().filter(|el| el.is(CALENDAR)).filter_map(|el| el.attr("id")).map(str::to_owned).collect();
    let calendars = above.elements().filter(|el| el.is(CALENDAR) && el.attr("id").is_none_or(|id| !known.contains(id))).cloned();
    copy.add_calendars(calendars.map(|calendar| spelled(calendar, &prefix)).collect());
    let theirs = |entry: &Element| {
        let mut entry = entry.clone();
        if from != to {
            keep_meaning(&mut entry, from, to);
        }
        spelled(entry, &prefix)
    };
    let mut met: BTreeSet<&str> = BTreeSet::new();
    let mut added = Vec::new();
    for (element, _) in above.entries() {
        if !met.insert(element) {
            continue;
        }
        if copy.entries_of(element).next().is_none() {
            added.extend(above.entries_of(element).map(&theirs));
            continue;
        }
        let counted = copy.entries_of(element).any(|own| states(own, Name::Quantity.place(), None, to));
        // The later of two entries wins, so it is taken over first.
        for other in above.entries_of(element).rev().map(&theirs) {
            let missing = missing(copy, element, &other, counted, to);
            copy.change_last(element, |own| missing.into_iter().for_each(|(place, parameter)| put_missing(own, place, parameter)));
        }
    }
    copy.append_entries(added);
}

/// The parameters of `theirs`, another scenario's entry for `element`, that no entry of `copy` for it states. `counted` says that the quantity is the copy's own, so that another's word on
/// whether the resource is there does not count.
fn missing<'a>(copy: &Scenario, element: &str, theirs: &'a Element, counted: bool, unit: TimeUnit) -> Vec<(Place, &'a Element)> {
    let mut found = Vec::new();
    for group in theirs.elements() {
        let Some(name) = ENTRY_ORDER.iter().find(|name| group.is(name)) else { continue };
        for parameter in group.elements() {
            let Some(local) = order_of(name).iter().find(|local| parameter.is(local)) else { continue };
            let place: Place = (*name, *local);
            let stated = copy.entries_of(element).any(|own| states(own, place, parameter.attr("name"), unit));
            if !stated && !(place == AVAILABILITY && counted) {
                found.push((place, parameter));
            }
        }
    }
    found
}

/// Puts into `own` the attributes and the parameters of `theirs` that it lacks.
fn take_over_parameters(own: &mut Element, theirs: Element) {
    for (name, value) in theirs.attrs.iter() {
        if !is_stated(name, own.attr(name)) && (own.attr(name).is_none() || is_stated(name, Some(value))) {
            own.set_attr(name, value);
        }
    }
    for parameter in theirs.children {
        let Node::Element(parameter) = parameter else { continue };
        if !own.elements().any(|el| el.space == parameter.space && el.local() == parameter.local() && normal(el).is_some()) {
            insert(own, parameter, SCENARIO_ORDER);
        }
    }
}

/// Whether `entry` has a value at `place` that is read. A parameter that no run uses is there or not; `name` is the one a property has.
fn states(entry: &Element, place: Place, name: Option<&str>, unit: TimeUnit) -> bool {
    parameters(entry, place).any(|parameter| match (normal(parameter), Name::at(place.0, place.1)) {
        (value, Some(Name::Needs)) => value.is_some_and(|value| selection(value).is_some()),
        (value, Some(name)) => value.is_some_and(|value| Value::read(name, value, unit).is_ok()),
        (value, None) if place == AVAILABILITY => value.is_some_and(|value| truth(value).is_some()),
        (_, None) => parameter.attr("name") == name,
    })
}

/// Puts `parameter` into `own`, which does not state it: its normal value before the one there that is not read, else the whole of it.
fn put_missing(own: &mut Element, place: Place, parameter: &Element) {
    let is_used = Name::at(place.0, place.1).is_some() || place == AVAILABILITY;
    if is_used && parameters(own, place).next().is_some() {
        if let Some(value) = normal(parameter) {
            put_first(own, place, value);
        }
        return;
    }
    let prefix = own.prefix().to_owned();
    if let Some(group) = own.children.iter_mut().filter_map(as_element_mut).find(|group| group.is(place.0)) {
        insert(group, parameter.clone(), order_of(place.0));
        return;
    }
    insert(own, Element::new(&prefix, place.0, &[]).with(parameter.clone()), ENTRY_ORDER);
}

/// Puts `value` before the values of the last parameter at `place`, the one that counts.
fn put_first(own: &mut Element, place: Place, value: &Element) {
    let groups = own.children.iter_mut().filter_map(as_element_mut).filter(|group| group.is(place.0));
    let there = groups.flat_map(|group| group.children.iter_mut().filter_map(as_element_mut)).rfind(|el| el.is(place.1));
    if let Some(there) = there {
        let first = there.children.iter().position(|node| matches!(node, Node::Element(el) if is_value(el)));
        let at = first.unwrap_or(there.children.len());
        there.children.insert(at, Node::Element(value.clone()));
    }
}

fn as_element_mut(node: &mut Node) -> Option<&mut Element> {
    match node {
        Node::Element(el) => Some(el),
        Node::Other(_) => None,
    }
}

/// The attribute that declares `prefix`.
pub(super) fn declaration(prefix: &str) -> String {
    if prefix.is_empty() { "xmlns".to_owned() } else { format!("xmlns:{prefix}") }
}

/// `el` with the names of BPSim's elements spelled with `prefix`, which stands for BPSim where it goes. An element that declares the prefix itself has names that hold wherever it stands.
pub(super) fn spelled(mut el: Element, prefix: &str) -> Element {
    let declaration = declaration(prefix);
    {
        let mut open = vec![&mut el];
        while let Some(el) = open.pop() {
            if el.attrs.get(&declaration).is_some() {
                continue;
            }
            if el.space == Space::Bpsim && el.prefix() != prefix {
                el.name = Arc::from(prefixed(prefix, el.local()));
            }
            open.extend(el.children.iter_mut().filter_map(as_element_mut));
        }
    }
    el
}

/// Makes the values in `el` that belong to a calendar name it by its new id.
fn follow_calendars(el: &mut Element, renamed: &BTreeMap<String, String>) {
    let mut open = vec![el];
    while let Some(el) = open.pop() {
        if let Some(id) = el.attr("validFor").and_then(|id| renamed.get(id)) {
            el.set_attr("validFor", id);
        }
        open.extend(el.children.iter_mut().filter_map(as_element_mut));
    }
}
