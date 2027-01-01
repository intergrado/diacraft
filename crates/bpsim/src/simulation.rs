//! The simulation of a drawing: its scenarios and their values, over the tree they are kept in.

mod chain;
mod data;
mod entry;
mod head;
mod level;
mod outward;
mod parts;
mod scenario;
mod unread;

pub use head::Head;
pub use unread::Unread;

pub(crate) use data::Data;
pub(crate) use entry::{Change, Place, insert, is_said, is_spent, is_value, normal, parameters, put_in_group, retain, take_in_group};
pub(crate) use outward::{follow, follow_values};
pub(crate) use parts::Parts;
pub(crate) use scenario::Scenario;
pub(crate) use unread::selection;

use std::sync::Arc;

use diacraft_doc::RawNode;
use diacraft_sim::TimeUnit;

use crate::error::Problem;
use crate::schema::{CALENDAR, EXTENSION, PROPERTIES, REQUEST};
use crate::tree::Element;
use crate::unit;
use crate::value::{Name, Value, truth};
use crate::work;
use chain::Chain;

/// The place of the parameter that says whether a resource is there at all.
pub(crate) const AVAILABILITY: Place = (crate::schema::RESOURCES, "Availability");

/// The unit of a scenario that names none, by the standard.
const DEFAULT_UNIT: TimeUnit = TimeUnit::Minute;

/// The simulation of a drawing. It holds everything its element holds, read or not, each node at its place.
#[derive(Clone, Debug, PartialEq)]
pub struct Simulation {
    /// The prefix of DiaCraft's namespace.
    pub(crate) own: Arc<str>,
    /// What stands before and after the data that is read.
    pub(crate) beside: (Vec<RawNode>, Vec<RawNode>),
    pub(crate) data: Option<Box<Data>>,
    pub(crate) scenarios: Vec<Scenario>,
    /// How many elements and how many entries the data has, for the limits of the read.
    pub(crate) elements: usize,
    pub(crate) entries: usize,
    heads: Vec<Head>,
    /// For each scenario the place of the one it inherits from, and its unit of time.
    parents: Vec<Option<usize>>,
    units: Vec<TimeUnit>,
}

/// Where a value of a scenario stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// In the scenario itself.
    Own,
    /// In one it inherits from.
    Inherited,
}

/// A value, and where it stands.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub value: Value,
    pub from: Origin,
}

impl Simulation {
    /// A simulation with no scenario. `own_prefix` is the prefix that the drawing's `Data` element binds to DiaCraft's namespace, `dc` in a new one.
    pub fn new(own_prefix: &str) -> Simulation {
        Simulation::of(own_prefix, (Vec::new(), Vec::new()), None)
    }

    pub(crate) fn of(own_prefix: &str, beside: (Vec<RawNode>, Vec<RawNode>), parts: Option<Parts>) -> Simulation {
        let (data, scenarios, elements, entries) = match parts {
            Some(parts) => (Some(Box::new(parts.data)), parts.scenarios, parts.elements, parts.entries),
            None => (None, Vec::new(), 0, 0),
        };
        let own = Arc::from(own_prefix);
        let mut simulation =
            Simulation { own, beside, data, scenarios, elements, entries, heads: Vec::new(), parents: Vec::new(), units: Vec::new() };
        simulation.refresh();
        simulation
    }

    /// The scenarios in their order, those that hold the results of a run among them.
    pub fn scenarios(&self) -> &[Head] {
        &self.heads
    }

    /// The elements that the scenario itself has values for, in the order of their names.
    pub fn elements_of(&self, scenario: &str) -> impl Iterator<Item = &str> {
        self.find(scenario).and_then(|at| self.scenarios.get(at)).into_iter().flat_map(|scenario| scenario.named_from(""))
    }

    /// The value `name` of `element`: the scenario's own, else the first that one finds along `inherits` (steps 1 and 2). A time has its unit with it. A cost for a time unit is
    /// for that of `scenario`, wherever it stands. [`Simulation::needs`] answers for [`Name::Needs`].
    pub fn value(&self, scenario: &str, element: &str, name: Name) -> Option<Found> {
        let at = self.find(scenario)?;
        let mut available = None;
        for holder in self.chain(at) {
            let from = if holder == at { Origin::Own } else { Origin::Inherited };
            if name == Name::Quantity {
                available = available.or_else(|| self.available(holder, element));
                if available == Some(false) {
                    return Some(Found { value: Value::Quantity(0), from });
                }
            }
            let Some(value) = self.stated(holder, element, name) else { continue };
            let value = match value {
                Value::UnitCost(cost) => Value::UnitCost(unit::cost_for_each(cost, self.unit(holder), self.unit(at))),
                value => value,
            };
            return Some(Found { value, from });
        }
        None
    }

    /// The names of what the scenario holds and no run uses: `calendars`, `requests`, `extensions` and `properties`.
    pub fn kept(&self, scenario: &str) -> Vec<&'static str> {
        let Some(scenario) = self.find(scenario).and_then(|at| self.scenarios.get(at)) else { return Vec::new() };
        let mut found = [("calendars", false), ("requests", false), ("extensions", false), ("properties", false)];
        let mut open: Vec<&Element> = scenario.elements().collect();
        while let Some(el) = open.pop() {
            let kinds = [el.is(CALENDAR), el.is(REQUEST), el.is(EXTENSION) && !level::is_own_extension(el), el.is(PROPERTIES)];
            for ((_, has), is) in found.iter_mut().zip(kinds) {
                *has |= is;
            }
            // Another program's extension is its own, whatever it holds.
            if !el.is(EXTENSION) {
                open.extend(el.elements());
            }
        }
        found.into_iter().filter(|(_, has)| *has).map(|(name, _)| name).collect()
    }

    /// What stands inside the drawing's `simulation` element. Nothing at all means that the drawing has no such element.
    pub fn into_nodes(self) -> Vec<RawNode> {
        let (mut nodes, after) = self.beside;
        nodes.extend(self.data.map(|data| data.into_node(self.scenarios)));
        nodes.extend(after);
        nodes
    }

    /// The place of the scenario with this id, the first when a file has it twice.
    pub(crate) fn find(&self, scenario: &str) -> Option<usize> {
        self.heads.iter().position(|head| head.id == scenario)
    }

    /// The scenario `at` and those it takes values from.
    pub(crate) fn chain(&self, at: usize) -> impl Iterator<Item = usize> {
        Chain::new(&self.parents, at).inspect(|_| work::step())
    }

    /// The unit of the times that name none in the scenario `at`, and the one its costs for a time unit are for.
    pub(crate) fn unit(&self, at: usize) -> TimeUnit {
        self.units.get(at).copied().unwrap_or(DEFAULT_UNIT)
    }

    /// The value that the scenario `at` itself states. The later of two counts, and one that is not read is none.
    pub(crate) fn stated(&self, at: usize, element: &str, name: Name) -> Option<Value> {
        self.normals(at, element, name.place()).find_map(|el| Value::read(name, el, self.unit(at)).ok())
    }

    /// Whether the scenario `at` itself says that the resource is there.
    pub(crate) fn available(&self, at: usize, element: &str) -> Option<bool> {
        self.normals(at, element, AVAILABILITY).find_map(truth)
    }

    /// The normal values that the scenario `at` holds at `place` for `element`, the last first.
    pub(crate) fn normals(&self, at: usize, element: &str, place: Place) -> impl Iterator<Item = &Element> {
        let entries = self.scenarios.get(at).into_iter().flat_map(move |scenario| scenario.entries_of(element).rev());
        entries.flat_map(move |entry| entry::parameters(entry, place).rev()).filter_map(entry::normal).inspect(|_| work::step())
    }

    /// The place of a scenario that can be edited.
    pub(crate) fn editable(&self, scenario: &str) -> Result<usize, Problem> {
        let at = self.find(scenario).ok_or_else(|| Problem::NoScenario(scenario.to_owned()))?;
        match self.heads.get(at) {
            Some(head) if head.output_of.is_some() => Err(Problem::Output(head.name.clone())),
            _ => Ok(at),
        }
    }

    /// Notes that the scenario `at` was edited: the date of its last change goes out, for it is no longer true.
    pub(crate) fn edited(&mut self, at: usize) {
        if let Some(scenario) = self.scenarios.get_mut(at) {
            scenario.shell.remove_attr("modified");
            if let Some(head) = self.heads.get_mut(at) {
                head.level = scenario.level();
                head.entries = scenario.len();
            }
        }
    }

    /// Reads the names of the scenarios, whose values each takes and in which unit it counts, after a change of any of them.
    pub(crate) fn refresh(&mut self) {
        let ids: Vec<&str> = self.scenarios.iter().map(Scenario::id).collect();
        let place = |scenario: &Scenario| scenario.shell.attr("inherits").and_then(|id| ids.iter().position(|known| *known == id));
        self.parents = self.scenarios.iter().map(place).collect();
        self.heads =
            self.scenarios.iter().zip(&self.parents).map(|(scenario, parent)| Head::of(scenario, parent.and_then(|at| ids.get(at)))).collect();
        self.units = self.units_with(None);
    }

    /// The unit of time of every scenario, by its own word or by that of the first it inherits from that has one. `other` is a scenario with another unit than its word.
    pub(crate) fn units_with(&self, other: Option<(usize, TimeUnit)>) -> Vec<TimeUnit> {
        let named = |(at, scenario): (usize, &Scenario)| match other {
            Some((changed, unit)) if changed == at => Some(unit),
            _ => scenario.parameters()?.attr("baseTimeUnit").and_then(unit::read),
        };
        let named: Vec<Option<TimeUnit>> = self.scenarios.iter().enumerate().map(named).collect();
        let unit = |at| Chain::new(&self.parents, at).find_map(|at| named.get(at).copied().flatten()).unwrap_or(DEFAULT_UNIT);
        (0..self.scenarios.len()).map(unit).collect()
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/bpsim/src/simulation/tests.rs"]
mod tests;
