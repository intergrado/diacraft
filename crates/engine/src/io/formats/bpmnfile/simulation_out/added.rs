//! What the copy of the simulation gets so that another tool reads the same values as DiaCraft: the rows of the shapes and the intervals of 0.

use diacraft_bpmn::model::{LinkKind, Position, Trigger};
use diacraft_bpsim::{Key, Name, Problem, Simulation, Value};
use diacraft_doc::Document;
use diacraft_sim::{Distribution, TimeUnit, Timing};

use super::Ids;
use crate::solutions::process::graph::{ElementKind, ProcessGraph};
use crate::solutions::process::simulation::takes::Links;
use crate::solutions::process::simulation::value::{self, PageValues, Source, Sourced};

/// Gives each scenario that is no output and inherits from none the values that only the rows of the shapes have.
///
/// # Errors
/// The data would pass a limit.
pub(super) fn rows(doc: &Document, simulation: &mut Simulation, graphs: &[ProcessGraph], ids: &dyn Ids) -> Result<(), Problem> {
    let roots: Vec<String> =
        simulation.scenarios().iter().filter(|head| head.output_of.is_none() && head.inherits.is_none()).map(|head| head.id.clone()).collect();
    let pages: Vec<&ProcessGraph> = graphs.iter().collect();
    let mut links = Links::new(doc);
    for scenario in roots {
        // The scenario is one of the simulation's own, so the values are always answered.
        let Ok(found) = value::resolve_in(doc, Some(&*simulation), Some(&scenario), &pages, &mut links) else { continue };
        for (graph, page) in graphs.iter().zip(&found.pages) {
            for (shape, value) in from_shapes(graph, page) {
                put(simulation, ids, &scenario, Key::Shape { page: graph.page, id: shape }, &value)?;
            }
        }
    }
    Ok(())
}

/// Gives each scenario that is no output an interval of 0 where an event that waits has arrivals and no interval. A scenario that another inherits from is done first.
///
/// # Errors
/// The data would pass a limit.
pub(super) fn intervals(simulation: &mut Simulation, graphs: &[ProcessGraph], ids: &dyn Ids) -> Result<(), Problem> {
    for scenario in from_the_top(simulation) {
        let unit = simulation.settings(&scenario).map_or(TimeUnit::Minute, |settings| settings.time_unit);
        let none = Value::Interval(Timing { draw: Distribution::Constant(0.0), unit });
        for graph in graphs {
            for (at, element) in graph.elements.iter().enumerate() {
                if !waits(graph, at) {
                    continue;
                }
                let key = Key::Shape { page: graph.page, id: element.shape };
                let name = key.to_string();
                let has = |name_of: Name| simulation.value(&scenario, &name, name_of).is_some();
                if has(Name::Arrivals) && !has(Name::Interval) {
                    put(simulation, ids, &scenario, key, &none)?;
                }
            }
        }
    }
    Ok(())
}

/// The values of `page` that come from the rows, each with its shape.
fn from_shapes(graph: &ProcessGraph, page: &PageValues) -> Vec<(u32, Value)> {
    let mut found = Vec::new();
    for (element, values) in graph.elements.iter().zip(&page.elements) {
        found.extend(row(&values.time).map(|time| (element.shape, Value::Time(time))));
        found.extend(row(&values.cost).map(|cost| (element.shape, Value::Cost(cost))));
    }
    for (flow, share) in graph.flows.iter().zip(&page.flows) {
        found.extend(row(share).map(|share| (flow.shape, Value::Probability(share))));
    }
    found
}

/// The value, when a row of the shape gives it.
fn row<T: Clone>(value: &Option<Sourced<T>>) -> Option<T> {
    value.as_ref().filter(|value| value.from == Source::Shape).map(|value| value.value.clone())
}

/// Gives the element of `key` the value, when the file holds it.
fn put(simulation: &mut Simulation, ids: &dyn Ids, scenario: &str, key: Key, value: &Value) -> Result<(), Problem> {
    if ids.reference(key).is_none() {
        return Ok(());
    }
    match simulation.set(scenario, &key.to_string(), value) {
        Err(Problem::TooLarge) => Err(Problem::TooLarge),
        // A row holds a value that a run takes, or it was not read as one.
        _ => Ok(()),
    }
}

/// The scenarios that are no output, each after the one it inherits from.
fn from_the_top(simulation: &Simulation) -> Vec<String> {
    let heads = simulation.scenarios();
    let above = |id: &str| heads.iter().find(|head| head.id == id).and_then(|head| head.inherits.as_deref());
    // A circle of `inherits` ends the count at the number of the scenarios.
    let depth = |id: &str| std::iter::successors(above(id), |id| above(id)).take(heads.len()).count();
    let mut found: Vec<(usize, String)> =
        heads.iter().filter(|head| head.output_of.is_none()).map(|head| (depth(&head.id), head.id.clone())).collect();
    found.sort_by_key(|(depth, _)| *depth);
    found.into_iter().map(|(_, id)| id).collect()
}

/// Whether the element `at` of `graph` is an event that another tool would never let happen without an interval: a start event, or one that catches in the flow and waits for no other
/// event and no message.
fn waits(graph: &ProcessGraph, at: usize) -> bool {
    let Some(element) = graph.elements.get(at) else { return false };
    let ElementKind::Event { position, trigger } = element.kind else { return false };
    match position {
        Position::Start | Position::StartNonInterrupting => true,
        Position::Intermediate | Position::IntermediateNonInterrupting => {
            let is_sent = |flow: &crate::solutions::process::graph::Connector| {
                matches!(flow.kind, LinkKind::Message) && flow.to.is_some_and(|to| to.element == Some(at))
            };
            // An event on the edge of an activity happens when its own time says, so a 0 would change what the run does.
            element.attached_to.is_none() && !matches!(trigger, Trigger::Link | Trigger::Signal) && !graph.flows.iter().any(is_sent)
        }
        Position::IntermediateThrowing | Position::End => false,
    }
}
