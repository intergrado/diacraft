//! Where a run finds each value: in the scenario, in those it inherits from, on the shape, else by default. One call answers for all the pages asked.

use std::collections::{BTreeMap, HashSet};

use diacraft_bpsim::{Key, Name, Origin, Settings, Simulation, Value};
use diacraft_doc::Document;
use diacraft_sim::{Distribution, How, Need, Needs, ResourceId, TimeUnit, Timing};

use super::held::{self, Held};
use super::rows::{self, Said};
use super::takes::{Links, Takes};
use super::words;
use crate::draw::Problem;
use crate::error::shown;
use crate::solutions::process::graph::{Connector, Element, ElementKind, ProcessGraph};

/// What a value that stands on something that takes none is said to be.
const TAKES_NONE: &str = crate::said!("It takes no such value.");

/// What a row of the responsible that names an item its list does not have is said to be.
const NO_SUCH_ITEM: &str = crate::said!("Responsible names no resource of the drawing's list.");

/// Where a value comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    Scenario,
    Inherited,
    Shape,
    Default,
}

/// A value, and where it comes from.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Sourced<T> {
    pub(crate) value: T,
    pub(crate) from: Source,
}

/// The values of one element or resource. A value that it does not take, or that is not given and has no default, is `None`.
/// The resources of `needs` are told by their numbers in the drawing's list.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Values {
    pub(crate) arrivals: Option<Sourced<u32>>,
    pub(crate) probability: Option<Sourced<f64>>,
    pub(crate) interval: Option<Sourced<Timing>>,
    pub(crate) time: Option<Sourced<Timing>>,
    pub(crate) cost: Option<Sourced<f64>>,
    pub(crate) needs: Option<Sourced<Needs>>,
    pub(crate) quantity: Option<Sourced<u32>>,
    pub(crate) unit_cost: Option<Sourced<f64>>,
}

/// The values of one page, each list by the places of the page's graph.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PageValues {
    pub(crate) page: u32,
    /// What each element takes.
    pub(crate) takes: Vec<Takes>,
    pub(crate) elements: Vec<Values>,
    /// The probability of each flow that is given one.
    pub(crate) flows: Vec<Option<Sourced<f64>>>,
}

/// A value that is held and that no run reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Unread {
    pub(crate) page: Option<u32>,
    pub(crate) shape: Option<u32>,
    pub(crate) resource: Option<u32>,
    /// BPSim's name of the parameter.
    pub(crate) parameter: String,
    pub(crate) what: String,
}

/// What a scenario and the drawing together say.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Resolved {
    /// The settings of the scenario, `None` when none is asked.
    pub(crate) settings: Option<Settings>,
    /// Whether the scenario holds the results of a run, so that none can be made of it.
    pub(crate) holds_results: bool,
    pub(crate) pages: Vec<PageValues>,
    /// The resources of the drawing's list by their numbers.
    pub(crate) resources: BTreeMap<u32, Values>,
    pub(crate) unread: Vec<Unread>,
}

/// What is read once and asked for every element.
struct Reading<'a> {
    doc: &'a Document,
    scenario: Option<(&'a Simulation, &'a str)>,
    base: TimeUnit,
    resources: Vec<(u32, String)>,
    /// The number of each resource by its name in small letters.
    numbers: BTreeMap<String, u32>,
}

/// What the scenario `scenario` and the shapes say of every element and flow of `pages` and of every resource. With no scenario, what the shapes and the defaults say.
///
/// # Errors
/// The drawing's simulation is not read, or has no such scenario.
pub(crate) fn resolve(doc: &Document, scenario: Option<&str>, pages: &[&ProcessGraph], links: &mut Links<'_>) -> Result<Resolved, Problem> {
    let simulation = match Held::of(doc) {
        Held::Absent => None,
        Held::Unreadable(why) => return Err(held::refusal(doc, why)),
        Held::Data(simulation) => Some(simulation),
    };
    resolve_in(doc, simulation.as_ref(), scenario, pages, links)
}

/// [`resolve`] in a simulation that is held already, or in a changed copy of it.
///
/// # Errors
/// The simulation has no such scenario.
pub(crate) fn resolve_in(
    doc: &Document,
    simulation: Option<&Simulation>,
    scenario: Option<&str>,
    pages: &[&ProcessGraph],
    links: &mut Links<'_>,
) -> Result<Resolved, Problem> {
    let asked = match scenario {
        None => None,
        Some(id) => Some(
            simulation
                .filter(|simulation| simulation.scenarios().iter().any(|head| head.id == id))
                .map(|simulation| (simulation, id))
                .ok_or_else(|| Problem::bad(format!("The drawing has no scenario {}.", shown(id))))?,
        ),
    };
    let settings = asked.and_then(|(simulation, id)| simulation.settings(id));
    let base = settings.as_ref().map_or(TimeUnit::Minute, |settings| settings.time_unit);
    let resources = rows::resources(doc);
    let numbers = resources.iter().map(|(number, name)| (name.to_lowercase(), *number)).collect();
    let reading = Reading { doc, scenario: asked, base, resources, numbers };
    let holds_results = asked.is_some_and(|(simulation, id)| simulation.scenarios().iter().any(|head| head.id == id && head.output_of.is_some()));
    let mut found = Resolved { settings, holds_results, ..Resolved::default() };
    for graph in pages {
        let page = page_values(&reading, graph, links, &mut found.unread);
        found.pages.push(page);
    }
    for (number, _) in &reading.resources {
        let values = resource_values(&reading, *number, &mut found.unread);
        found.resources.insert(*number, values);
    }
    unread_of_scenario(&reading, pages, &mut found.unread);
    Ok(found)
}

fn page_values(reading: &Reading<'_>, graph: &ProcessGraph, links: &mut Links<'_>, unread: &mut Vec<Unread>) -> PageValues {
    let mut page = PageValues { page: graph.page, ..PageValues::default() };
    for (at, element) in graph.elements.iter().enumerate() {
        let takes = Takes::of(graph, links, at);
        page.takes.push(takes);
        page.elements.push(element_values(reading, graph.page, element, takes, unread));
    }
    for flow in &graph.flows {
        page.flows.push(flow_value(reading, graph.page, flow, unread));
    }
    page
}

fn element_values(reading: &Reading<'_>, page: u32, element: &Element, takes: Takes, unread: &mut Vec<Unread>) -> Values {
    let of = (page, element.shape);
    let key = Key::Shape { page, id: element.shape }.to_string();
    note_left(reading, &key, of, takes, unread);
    let mut values = Values::default();
    for name in takes.names() {
        if let Some(found) = stated(reading, &key, name) {
            keep(&mut values, found);
        }
    }
    let is_activity = matches!(element.kind, ElementKind::Task { .. } | ElementKind::SubProcess { .. });
    let shape_rows = if is_activity { rows::read(reading.doc, page, element.shape, reading.base) } else { rows::ShapeRows::default() };
    if takes.has(Name::Time) && values.time.is_none() {
        let none = Timing { draw: Distribution::Constant(0.0), unit: reading.base };
        values.time = Some(row_or(shape_rows.time, none, of, Name::Time, unread));
    } else if is_activity && !takes.has(Name::Time) && shape_rows.time != Said::Nothing {
        unread.push(note(of, Name::Time, TAKES_NONE.to_owned()));
    }
    if takes.has(Name::Cost) && values.cost.is_none() {
        values.cost = Some(row_or(shape_rows.cost, 0.0, of, Name::Cost, unread));
    }
    if takes.has(Name::Probability) && values.probability.is_none() {
        values.probability = Some(Sourced { value: 0.0, from: Source::Default });
    }
    if takes.has(Name::Needs) {
        if shape_rows.unfound {
            unread.push(note(of, Name::Needs, NO_SUCH_ITEM.to_owned()));
        }
        values.needs = Some(needs_of(reading, of, &shape_rows.responsible, unread));
    }
    values
}

fn flow_value(reading: &Reading<'_>, page: u32, flow: &Connector, unread: &mut Vec<Unread>) -> Option<Sourced<f64>> {
    let takes = Takes::of_flow(flow);
    let of = (page, flow.shape);
    let key = Key::Shape { page, id: flow.shape }.to_string();
    note_left(reading, &key, of, takes, unread);
    if !takes.has(Name::Probability) {
        return None;
    }
    if let Some(Sourced { value: Value::Probability(share), from }) = stated(reading, &key, Name::Probability) {
        return Some(Sourced { value: share, from });
    }
    match rows::read(reading.doc, page, flow.shape, reading.base).probability {
        Said::Nothing => None,
        Said::Value(share) => Some(Sourced { value: share, from: Source::Shape }),
        Said::Unread(what) => {
            unread.push(note(of, Name::Probability, what.to_owned()));
            None
        }
    }
}

/// What the scenario or one it inherits from states. What is needed is no such value.
fn stated(reading: &Reading<'_>, element: &str, name: Name) -> Option<Sourced<Value>> {
    let (simulation, id) = reading.scenario?;
    let found = simulation.value(id, element, name)?;
    Some(Sourced { value: found.value, from: source(found.from) })
}

fn source(origin: Origin) -> Source {
    match origin {
        Origin::Own => Source::Scenario,
        Origin::Inherited => Source::Inherited,
    }
}

fn keep(values: &mut Values, found: Sourced<Value>) {
    let from = found.from;
    match found.value {
        Value::Arrivals(value) => values.arrivals = Some(Sourced { value, from }),
        Value::Probability(value) => values.probability = Some(Sourced { value, from }),
        Value::Interval(value) => values.interval = Some(Sourced { value, from }),
        Value::Time(value) => values.time = Some(Sourced { value, from }),
        Value::Cost(value) => values.cost = Some(Sourced { value, from }),
        Value::Quantity(value) => values.quantity = Some(Sourced { value, from }),
        Value::UnitCost(value) => values.unit_cost = Some(Sourced { value, from }),
    }
}

/// The value of the row, else `default`. A row that is not read is noted.
fn row_or<T>(row: Said<T>, default: T, of: (u32, u32), name: Name, unread: &mut Vec<Unread>) -> Sourced<T> {
    match row {
        Said::Value(value) => Sourced { value, from: Source::Shape },
        Said::Nothing => Sourced { value: default, from: Source::Default },
        Said::Unread(what) => {
            unread.push(note(of, name, what.to_owned()));
            Sourced { value: default, from: Source::Default }
        }
    }
}

fn note(of: (u32, u32), name: Name, what: String) -> Unread {
    Unread { page: Some(of.0), shape: Some(of.1), resource: None, parameter: words::parameter(name).to_owned(), what }
}

/// Notes each value that the scenario has for something that does not take it.
fn note_left(reading: &Reading<'_>, element: &str, of: (u32, u32), takes: Takes, unread: &mut Vec<Unread>) {
    let Some((simulation, id)) = reading.scenario else { return };
    for name in Name::ALL.into_iter().filter(|name| !takes.has(*name)) {
        let is_held = match name {
            Name::Needs => simulation.needs(id, of, &[]).from.is_some(),
            _ => simulation.value(id, element, name).is_some(),
        };
        if is_held {
            unread.push(note(of, name, TAKES_NONE.to_owned()));
        }
    }
}

/// What the activity needs: one of each name in Responsible, else what the entries of the roles make of them.
fn needs_of(reading: &Reading<'_>, of: (u32, u32), responsible: &[String], unread: &mut Vec<Unread>) -> Sourced<Needs> {
    let mut numbers: Vec<u32> = Vec::new();
    for name in responsible {
        match reading.numbers.get(&name.to_lowercase()) {
            Some(number) if !numbers.contains(number) => numbers.push(*number),
            Some(_) => {}
            None => unread.push(note(of, Name::Needs, format!(crate::said!("The drawing has no resource called {name}."), name = shown(name)))),
        }
    }
    let (how, needs, from) = match reading.scenario {
        Some((simulation, id)) => {
            let needed = simulation.needs(id, of, &numbers);
            if let Some(why) = needed.unread {
                unread.push(note(of, Name::Needs, why.to_string()));
            }
            (needed.needs.how, needed.needs.of.iter().map(|need| (need.resource, need.quantity)).collect::<Vec<_>>(), needed.from.map(source))
        }
        None => (How::All, numbers.iter().map(|number| (*number, 1)).collect::<Vec<_>>(), None),
    };
    let from = from.unwrap_or(if numbers.is_empty() { Source::Default } else { Source::Shape });
    let mut listed = Vec::new();
    for (resource, quantity) in needs {
        if reading.numbers.values().any(|number| *number == resource) {
            listed.push(Need { resource: ResourceId(resource), quantity });
        } else {
            unread.push(note(of, Name::Needs, format!(crate::said!("The drawing has no resource {resource}."), resource = resource)));
        }
    }
    Sourced { value: Needs { how, of: listed }, from }
}

fn resource_values(reading: &Reading<'_>, number: u32, unread: &mut Vec<Unread>) -> Values {
    let key = Key::Resource(number).to_string();
    let takes = Takes::of_resource();
    let mut values = Values::default();
    for name in takes.names() {
        if let Some(found) = stated(reading, &key, name) {
            keep(&mut values, found);
        }
    }
    if let Some((simulation, id)) = reading.scenario {
        for name in Name::ALL.into_iter().filter(|name| !takes.has(*name) && *name != Name::Needs) {
            if simulation.value(id, &key, name).is_some() {
                let parameter = words::parameter(name).to_owned();
                unread.push(Unread { page: None, shape: None, resource: Some(number), parameter, what: TAKES_NONE.to_owned() });
            }
        }
    }
    values.quantity.get_or_insert(Sourced { value: 1, from: Source::Default });
    values.cost.get_or_insert(Sourced { value: 0.0, from: Source::Default });
    values.unit_cost.get_or_insert(Sourced { value: 0.0, from: Source::Default });
    values
}

/// Notes what the scenario and those it inherits from hold for the pages asked and for the resources in a form that is not read.
fn unread_of_scenario(reading: &Reading<'_>, pages: &[&ProcessGraph], unread: &mut Vec<Unread>) {
    let Some((simulation, id)) = reading.scenario else { return };
    let asked: HashSet<u32> = pages.iter().map(|graph| graph.page).collect();
    let mut met = HashSet::new();
    let mut at = Some(id.to_owned());
    while let Some(id) = at.take() {
        if !met.insert(id.clone()) {
            break;
        }
        for left in simulation.unread(&id) {
            let (page, shape, resource) = match Key::read(&left.element) {
                Some(Key::Shape { page, id } | Key::Role { page, id, .. }) if asked.contains(&page) => (Some(page), Some(id), None),
                Some(Key::Resource(number)) => (None, None, Some(number)),
                _ => continue,
            };
            unread.push(Unread { page, shape, resource, parameter: left.parameter, what: left.why.to_string() });
        }
        at = simulation.scenarios().iter().find(|head| head.id == id).and_then(|head| head.inherits.clone());
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/simulation/value/tests.rs"]
mod tests;
