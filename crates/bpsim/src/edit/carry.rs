//! The values that go with shapes to a clipboard and come with them into a drawing: a simulation that holds their entries alone, and its entries put into another.

use std::collections::BTreeSet;

use diacraft_sim::TimeUnit;

use super::copy::{declaration, spelled};
use super::units::keep_meaning;
use crate::error::Problem;
use crate::key::Key;
use crate::names::BPSIM_URN;
use crate::schema::SCENARIO_PARAMETERS;
use crate::selection::Selection;
use crate::simulation::{Change, Data, Head, Scenario, Simulation, is_spent, parameters, retain, selection};
use crate::tree::Element;
use crate::unit;
use crate::value::Name;

/// How an entry arrives in a scenario: the units it comes from and goes to, the prefix of BPSim there, and what its shape and its resources are there.
struct Arrival<'a> {
    units: (TimeUnit, TimeUnit),
    prefix: String,
    shape: &'a dyn Fn(u32, u32) -> Option<(u32, u32)>,
    resource: &'a dyn Fn(u32) -> Option<u32>,
}

/// What putting the entries of one scenario into another did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Taken {
    /// Whether any entry was put in.
    pub changed: bool,
    /// The numbers, in the data the entries come from, of the resources whose needs were left out.
    pub left_out: BTreeSet<u32>,
}

impl Arrival<'_> {
    /// The entry that `entry`, of the element `key`, becomes; `None` for one of no shape that came, and for a role with no resource left.
    fn of(&self, key: Key, entry: &Element, left_out: &mut BTreeSet<u32>) -> Option<Element> {
        let (page, id, role) = match key {
            Key::Shape { page, id } => (page, id, None),
            Key::Role { page, id, resource } => (page, id, Some(resource)),
            Key::Page(_) | Key::Resource(_) => return None,
        };
        let (page, id) = (self.shape)(page, id)?;
        let mut entry = spelled(entry.clone(), &self.prefix);
        entry.remove_attr("id");
        keep_meaning(&mut entry, self.units.0, self.units.1);
        let mut first = None;
        let gone = retain(&mut entry, Name::Needs.place(), &mut |value| {
            let Some(old) = selection(value) else { return true };
            let Some(new) = self.selected(&old, left_out) else { return false };
            first = first.or_else(|| new.choices.first().and_then(|choice| Key::resource(&choice.name)));
            if new != old
                && let Some(text) = new.write(value.prefix())
            {
                value.set_attr("value", &text);
            }
            true
        });
        if gone > 0 && is_spent(&entry) {
            return None;
        }
        let element = match role {
            None => Key::Shape { page, id },
            Some(was) => {
                let Some(resource) = first.or_else(|| (self.resource)(was)) else {
                    left_out.insert(was);
                    return None;
                };
                Key::Role { page, id, resource }
            }
        };
        entry.set_attr("elementRef", &element.to_string());
        Some(entry)
    }

    /// `selection` with the numbers that its resources have here, `None` when no alternative is left. A name that is no resource of a drawing stays as it is.
    fn selected(&self, selection: &Selection, left_out: &mut BTreeSet<u32>) -> Option<Selection> {
        let mut choices = selection.choices.clone();
        choices.retain_mut(|choice| {
            let Some(was) = Key::resource(&choice.name) else { return true };
            if let Some(now) = (self.resource)(was) {
                choice.name = Key::Resource(now).to_string();
                return true;
            }
            // A need of none of a resource that is not there says nothing.
            if choice.quantity > 0 {
                left_out.insert(was);
            }
            false
        });
        (!choices.is_empty()).then_some(Selection { choices, any: selection.any })
    }
}

impl Simulation {
    /// What the scenarios say of the shapes `shapes`, each a page and a shape on it: a simulation of its own under `own_prefix`. It holds, for each scenario with an entry of one of them or of a
    /// role on one, its id, its name, the unit it counts in and those entries in their order, every time with its unit. A scenario that holds results is left out, and so is all else of one.
    pub fn of_shapes(&self, shapes: &BTreeSet<(u32, u32)>, own_prefix: &str) -> Simulation {
        let mut carried = Simulation::new(own_prefix);
        let held = self.scenarios().iter().zip(&self.scenarios).enumerate().filter(|(_, (head, _))| head.output_of.is_none());
        for (at, (head, scenario)) in held {
            let places = places_of(scenario, shapes);
            if !places.is_empty() {
                carried.push_scenario(self.carried(scenario, head, self.unit(at), &places));
            }
        }
        carried.refresh();
        carried
    }

    /// The numbers of the resources that the roles and their selections name.
    pub fn resources_named(&self) -> BTreeSet<u32> {
        let mut found = BTreeSet::new();
        for (element, entry) in self.scenarios.iter().flat_map(Scenario::entries) {
            let Some(Key::Role { resource, .. }) = Key::read(element) else { continue };
            found.insert(resource);
            let values = parameters(entry, Name::Needs.place()).flat_map(Element::elements);
            for choice in values.filter_map(selection).flat_map(|selection| selection.choices) {
                found.extend(Key::resource(&choice.name));
            }
        }
        found
    }

    /// Puts after the last entry of the scenario `into` what the scenario `of` of `from` says of each shape that `shape` gives a copy of, for that copy: each time means what it did, in the
    /// unit of this scenario. `resource` gives the number here of a resource of `from`. A need whose resource has none is left out, an "any" need loses that alternative alone, and a role
    /// whose resource went stands on the first that is left.
    ///
    /// # Errors
    /// The scenario is not there or holds results, or the data would pass a limit.
    pub fn take_in(
        &mut self,
        into: &str,
        from: &Simulation,
        of: &str,
        shape: &dyn Fn(u32, u32) -> Option<(u32, u32)>,
        resource: &dyn Fn(u32) -> Option<u32>,
    ) -> Result<Taken, Problem> {
        let at = self.editable(into)?;
        let mut taken = Taken::default();
        let Some(source_at) = from.find(of) else { return Ok(taken) };
        let (Some(source), Some(target)) = (from.scenarios.get(source_at), self.scenarios.get(at)) else { return Ok(taken) };
        let arrival = Arrival { units: (from.unit(source_at), self.unit(at)), prefix: target.shell.prefix().to_owned(), shape, resource };
        let made: Vec<Element> =
            source.entries().filter_map(|(element, entry)| arrival.of(Key::read(element)?, entry, &mut taken.left_out)).collect();
        if made.is_empty() {
            return Ok(taken);
        }
        let elements = made.iter().fold(0_usize, |count, entry| count.saturating_add(entry.count()));
        self.room_for(elements, made.len())?;
        let count = made.len();
        if at < self.scenarios.len() {
            let mut scenario = self.scenarios.remove(at);
            self.adopt_prefixes(&mut scenario, source);
            scenario.append_entries(made);
            self.scenarios.insert(at, scenario);
            self.count(Change { added: elements, removed: 0 });
            self.entries = self.entries.saturating_add(count);
            self.edited(at);
            taken.changed = true;
        }
        Ok(taken)
    }

    /// The scenario that `source`, with the head `head`, becomes in a copy of the entries at `places`.
    fn carried(&self, source: &Scenario, head: &Head, unit: TimeUnit, places: &BTreeSet<usize>) -> Scenario {
        let prefix = source.shell.prefix();
        let mut shell = Element::new(prefix, "Scenario", &[("id", head.id.as_str()), ("name", head.name.as_str())]);
        // The declarations its content stands in: those of the data and then its own, and one for its prefix when both lack it.
        let around = self.data.iter().flat_map(|data| data.shell.attrs.iter());
        for (name, uri) in around.chain(source.shell.attrs.iter()).filter(|(name, _)| *name == "xmlns" || name.starts_with("xmlns:")) {
            shell.set_attr(name, uri);
        }
        let own = declaration(prefix);
        if shell.attrs.get(&own).is_none() {
            shell.attrs.push(&own, BPSIM_URN);
        }
        let mut shell = shell.with(Element::new(prefix, SCENARIO_PARAMETERS, &[("baseTimeUnit", unit::write(unit))]));
        for entry in places.iter().filter_map(|at| source.entry(*at)) {
            let mut entry = entry.clone();
            entry.remove_attr("id");
            // The unit is the same, so this only writes it on every time that names none.
            keep_meaning(&mut entry, unit, unit);
            shell = shell.with(entry);
        }
        Scenario::new(Vec::new(), shell, source.own_bound)
    }

    /// Puts a scenario after the last, and counts it.
    fn push_scenario(&mut self, made: Scenario) {
        let (elements, entries) = (made.count(), made.entry_count());
        let own = self.own.clone();
        self.data.get_or_insert_with(|| Box::new(Data::made(&own)));
        self.scenarios.push(made);
        self.count(Change { added: elements, removed: 0 });
        self.entries = self.entries.saturating_add(entries);
    }
}

/// The places of the entries of `shapes` and of the roles on them, in the order of the data.
fn places_of(scenario: &Scenario, shapes: &BTreeSet<(u32, u32)>) -> BTreeSet<usize> {
    let mut places = BTreeSet::new();
    for (page, id) in shapes {
        let element = Key::Shape { page: *page, id: *id }.to_string();
        places.extend(scenario.positions_of(&element).iter().copied());
        for role in scenario.named_from(&format!("{element}.r")) {
            places.extend(scenario.positions_of(role).iter().copied());
        }
    }
    places
}
