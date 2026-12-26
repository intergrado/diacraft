//! What is assumed of a model at one level: the values that the drawing and its scenario have for it, with what is given by a default alone left open.

use std::collections::{BTreeMap, HashMap, HashSet};

use diacraft_sim::{Kind, Level, Need, Needs, NodeData, Resource, ResourceId, Scenario, TimeUnit};

use super::left_out::{LeftOut, who_first};
use super::model::{Drawn, Origin};
use super::pages::Page;
use super::places::Place;
use super::value::{Resolved, Source, Sourced, Unread, Values};
use crate::error::shown;

/// The seed of a scenario that has none.
const SEED: u64 = 1;

/// The most notes that one run has.
const MOST_NOTES: usize = 1_000;

/// The scenario of `drawn` by the values `resolved`, which has those of the pages in their order. `resources` are the numbers and names of the drawing's list. At a level nothing of a higher
/// one is in it.
pub(super) fn of(resolved: &Resolved, drawn: &Drawn, resources: &[(u32, String)], level: Level) -> Scenario {
    let settings = resolved.settings.as_ref();
    let timed = settings.filter(|_| level >= Level::Time);
    let resources = if level >= Level::Resources { resources } else { &[] };
    let places: BTreeMap<u32, ResourceId> = resources.iter().zip(0..).map(|((number, _), at)| (*number, ResourceId(at))).collect();
    let none = Values::default();
    let values = |of: &Origin| resolved.pages.get(of.page).and_then(|page| page.elements.get(of.at)).unwrap_or(&none);
    Scenario {
        unit: settings.map_or(TimeUnit::Minute, |settings| settings.time_unit),
        duration: timed.and_then(|settings| settings.duration),
        warm_up: timed.and_then(|settings| settings.warm_up),
        seed: settings.map_or(SEED, |settings| settings.seed.cast_unsigned()),
        nodes: drawn.model.nodes.iter().zip(&drawn.nodes).map(|(node, of)| node_data(&node.kind, values(of), &places, level)).collect(),
        flows: drawn.flows.iter().map(|of| given(resolved.pages.get(of.page)?.flows.get(of.at)?.as_ref())).collect(),
        resources: resources.iter().map(|(number, name)| resource(name, resolved.resources.get(number).unwrap_or(&none))).collect(),
    }
}

/// What the drawing and the scenario hold for the pages of the run and no run reads, though one at `level` would.
pub(super) fn notes(resolved: &Resolved, drawn: &Drawn, pages: &[Page], resources: &[(u32, String)], level: Level) -> Vec<LeftOut> {
    let mut unread = resolved.unread.iter().filter(|unread| level_of(&unread.parameter) <= level).peekable();
    if unread.peek().is_none() {
        return Vec::new();
    }
    let used: Vec<&Page> = drawn.used.iter().filter_map(|at| pages.get(*at)).collect();
    let mut names: HashMap<Place, String> = HashMap::new();
    for page in &used {
        crate::tally::core::model_step();
        let at = |id: u32| Place::Shape { page: page.graph.page, id };
        names.extend(page.graph.elements.iter().map(|element| (at(element.shape), who_first(element))));
        let flow_words = |name: &str| if name.is_empty() { "A flow without a name".to_owned() } else { format!("The flow {}", shown(name)) };
        names.extend(page.graph.flows.iter().map(|flow| (at(flow.shape), flow_words(&flow.name))));
    }
    names.extend(resources.iter().map(|(number, name)| (Place::Resource(*number), shown(name))));
    let mut told = HashSet::new();
    let note = |Unread { page, shape, resource, parameter, what }: &Unread| {
        let at = match (page, shape, resource) {
            (Some(page), Some(id), _) => Place::Shape { page: *page, id: *id },
            (_, _, Some(number)) => Place::Resource(*number),
            _ => return None,
        };
        // What is on no page of the run and in no list of the drawing is nobody's here.
        let of = names.get(&at)?;
        told.insert((at, parameter.clone(), what.clone())).then(|| LeftOut::value(at, of, parameter, what))
    };
    unread.filter_map(note).take(MOST_NOTES).collect()
}

/// What an element of the kind `kind` has of `values`. An event that waits has its interval as its time: how long until it happens.
fn node_data(kind: &Kind, values: &Values, places: &BTreeMap<u32, ResourceId>, level: Level) -> NodeData {
    crate::tally::core::model_step();
    let is_timed = level >= Level::Time;
    let is_costed = level >= Level::Resources;
    let interval = given(values.interval.as_ref()).filter(|_| is_timed);
    let (interval, time) = match kind {
        Kind::Catch(_) | Kind::Boundary { .. } => (None, interval),
        _ => (interval, given(values.time.as_ref()).filter(|_| is_timed)),
    };
    NodeData {
        arrivals: given(values.arrivals.as_ref()),
        interval,
        time,
        probability: given(values.probability.as_ref()),
        needs: values.needs.as_ref().filter(|_| is_costed).and_then(|needs| needed(&needs.value, places)),
        fixed_cost: given(values.cost.as_ref()).filter(|_| is_costed),
    }
}

/// `needs` with each resource by its place in the scenario. A quantity of 0 says that the resource is not needed.
fn needed(needs: &Needs, places: &BTreeMap<u32, ResourceId>) -> Option<Needs> {
    let asked = needs.of.iter().filter(|need| need.quantity > 0);
    let of: Vec<Need> = asked.filter_map(|need| Some(Need { resource: *places.get(&need.resource.0)?, quantity: need.quantity })).collect();
    (!of.is_empty()).then_some(Needs { how: needs.how, of })
}

fn resource(name: &str, values: &Values) -> Resource {
    Resource {
        name: name.to_owned(),
        quantity: values.quantity.as_ref().map_or(1, |quantity| quantity.value),
        fixed_cost: values.cost.as_ref().map_or(0.0, |cost| cost.value),
        unit_cost: values.unit_cost.as_ref().map_or(0.0, |cost| cost.value),
    }
}

/// The value, unless it comes from nowhere but its default: the simulation has the same one and says that it is missing.
fn given<T: Clone>(value: Option<&Sourced<T>>) -> Option<T> {
    value.filter(|value| value.from != Source::Default).map(|value| value.value.clone())
}

/// The first level that would read the parameter with this name of BPSim's.
fn level_of(parameter: &str) -> Level {
    match parameter {
        "InterTriggerTimer" | "TransferTime" | "QueueTime" | "WaitTime" | "SetUpTime" | "ProcessingTime" | "ValidationTime" | "ReworkTime"
        | "LagTime" | "Duration" | "ElapsedTime" => Level::Time,
        "Selection" | "Availability" | "Quantity" | "Role" | "Interruptible" | "Priority" | "FixedCost" | "UnitCost" => Level::Resources,
        _ => Level::Validation,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/simulation/scenario/tests.rs"]
mod tests;
