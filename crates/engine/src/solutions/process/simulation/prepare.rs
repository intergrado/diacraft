//! A process that is drawn, made ready to run at one level.

use diacraft_doc::Document;
use diacraft_sim::{Level, Model, Place as At, Scenario};

use super::left_out::LeftOut;
use super::pages::{self, Page};
use super::places::Place;
use super::takes::Links;
use super::{model, rows, scenario, value, words};
use crate::draw::Problem;
use crate::solutions::process::graph::ProcessGraph;

/// What a run needs, on plain values. It holds nothing of the drawing, so it stays as it is while the drawing changes.
#[derive(Clone, Debug, PartialEq)]
pub struct Prepared {
    pub model: Model,
    pub scenario: Scenario,
    /// The currency of the amounts of money, a code of ISO 4217 as the scenario has it.
    pub currency: String,
    /// Where each element of the model is drawn, then each of its sequence flows, then each resource of the scenario.
    pub places: Vec<Place>,
    /// What is drawn or given and a run goes on without.
    pub notes: Vec<LeftOut>,
}

impl Prepared {
    /// Where that is drawn which a finding or a note of the simulation is about; `None` for the whole of it and for a process.
    #[must_use]
    pub fn place(&self, at: At) -> Option<Place> {
        let (before, id) = match at {
            At::Model | At::Process(_) => return None,
            At::Node(node) => (0, node.0),
            At::Flow(flow) => (self.model.nodes.len(), flow.0),
            At::Resource(resource) => (self.model.nodes.len().saturating_add(self.model.flows.len()), resource.0),
        };
        self.places.get(before.checked_add(usize::try_from(id).ok()?)?).copied()
    }
}

/// The process on the page `page` of `doc` with the values of the scenario `scenario`, ready to run at `level`. Without a scenario the values are those of the shapes and the defaults.
///
/// Nothing is run and nothing is checked: [`check`](diacraft_sim::check) says what is wrong with it.
///
/// # Errors
/// There is no such page or scenario, the scenario holds the results of a run, the drawing's simulation is not read, the pages of sub-processes lead to each other in a ring, or the process
/// is larger than a simulation takes.
pub fn prepare(doc: &Document, page: u32, scenario: Option<&str>, level: Level) -> Result<Prepared, Problem> {
    let mut links = Links::new(doc);
    let pages = pages::read(doc, page, &mut links)?;
    let graphs: Vec<&ProcessGraph> = pages.iter().map(|page| &page.graph).collect();
    let resolved = value::resolve(doc, scenario, &graphs, &mut links)?;
    if let Some(settings) = resolved.settings.as_ref().filter(|_| resolved.holds_results) {
        return Err(Problem::bad(words::refusal(diacraft_bpsim::Problem::Output(settings.name.clone()))));
    }
    let resources = rows::resources(doc);
    let mut drawn = model::of(doc, &pages)?;
    // A run with no scenario counts in the base currency that BPSim names by default.
    let currency = resolved.settings.as_ref().map_or_else(|| "USD".to_owned(), |settings| settings.currency.clone());
    let scenario = scenario::of(&resolved, &drawn, &resources, level);
    let mut notes = std::mem::take(&mut drawn.notes);
    notes.extend(scenario::notes(&resolved, &drawn, &pages, &resources, level));
    let shape = |of: &model::Origin, id: fn(&ProcessGraph, usize) -> Option<u32>| {
        let graph = pages.get(of.page).map(|page: &Page| &page.graph);
        graph.and_then(|graph| Some(Place::Shape { page: graph.page, id: id(graph, of.at)? }))
    };
    let elements = drawn.nodes.iter().filter_map(|of| shape(of, |graph, at| graph.elements.get(at).map(|element| element.shape)));
    let flows = drawn.flows.iter().filter_map(|of| shape(of, |graph, at| graph.flows.get(at).map(|flow| flow.shape)));
    let listed = resources.iter().take(scenario.resources.len()).map(|(number, _)| Place::Resource(*number));
    let places = elements.chain(flows).chain(listed).collect();
    Ok(Prepared { model: drawn.model, scenario, currency, places, notes })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/simulation/prepare/tests.rs"]
mod tests;
