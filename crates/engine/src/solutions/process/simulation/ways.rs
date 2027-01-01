//! What the window tells of a gateway that is selected: its ways, in the order of the page, and whether the events after an event gateway race.

use diacraft_bpmn::model::{Gateway as Drawn, LinkKind};
use diacraft_doc::Document;
use diacraft_sim::{Gateway, Level, Place as At, racing_gateways};

use super::places::Place;
use super::prepare::prepare;
use crate::solutions::process::graph::{ElementKind, ProcessGraph};

/// The ways out of a gateway.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ways {
    /// What the gateway does with its flows.
    pub gateway: Gateway,
    /// Its outgoing sequence flows, in the order of the page.
    pub ways: Vec<Way>,
    /// Whether the first event to happen after it takes the token, at the level asked.
    pub races: bool,
}

/// One outgoing sequence flow of a gateway.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Way {
    /// The `ID` of the flow's shape.
    pub flow: u32,
    /// The flow's own words, empty for a flow with none.
    pub label: String,
    /// The name of the element it leads to, empty for one with no name.
    pub to: String,
    pub to_kind: WayTo,
}

/// What a flow leads to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WayTo {
    Task,
    SubProcess,
    Gateway,
    Event,
    /// A shape of another kind.
    Other,
    /// The end of the flow is loose.
    Nothing,
}

impl WayTo {
    fn of(kind: ElementKind) -> WayTo {
        match kind {
            ElementKind::Task { .. } => WayTo::Task,
            ElementKind::SubProcess { .. } => WayTo::SubProcess,
            ElementKind::Gateway { .. } => WayTo::Gateway,
            ElementKind::Event { .. } => WayTo::Event,
            _ => WayTo::Other,
        }
    }
}

/// The ways out of the gateway `shape` of the page `page`, as a run with the scenario `scenario` at `level` takes them. `None` for a shape that is no gateway that a
/// simulation runs, and for a page that cannot be read.
#[must_use]
pub fn gateway_ways(doc: &Document, page: u32, shape: u32, scenario: Option<&str>, level: Level) -> Option<Ways> {
    let graph = ProcessGraph::read(doc, page).ok()?;
    let (at, element) = graph.elements.iter().enumerate().find(|(_, element)| element.shape == shape)?;
    let ElementKind::Gateway { gateway, .. } = element.kind else { return None };
    let gateway = match gateway {
        Drawn::Exclusive => Gateway::Exclusive,
        Drawn::Inclusive => Gateway::Inclusive,
        Drawn::Parallel => Gateway::Parallel,
        Drawn::EventBased => Gateway::Event,
        Drawn::Complex | Drawn::ExclusiveEventStart | Drawn::ParallelEventStart => return None,
    };
    let flows = graph.outgoing(at).iter().filter_map(|place| graph.flows.get(*place));
    let ways = flows
        .filter(|flow| matches!(flow.kind, LinkKind::Sequence(_)))
        .map(|flow| {
            let to = flow.to.and_then(|reached| reached.element).and_then(|at| graph.elements.get(at));
            let name = to.map(|element| element.name.clone()).unwrap_or_default();
            let to_kind = to.map_or(WayTo::Nothing, |element| WayTo::of(element.kind));
            Way { flow: flow.shape, label: flow.name.clone(), to: name, to_kind }
        })
        .collect();
    let races = gateway == Gateway::Event && is_raced(doc, (page, shape), scenario, level);
    Some(Ways { gateway, ways, races })
}

fn is_raced(doc: &Document, (page, shape): (u32, u32), scenario: Option<&str>, level: Level) -> bool {
    let Ok(prepared) = prepare(doc, page, scenario, level) else { return false };
    let gateway = Some(Place::Shape { page, id: shape });
    racing_gateways(&prepared.model, &prepared.scenario, level).into_iter().any(|node| prepared.place(At::Node(node)) == gateway)
}
