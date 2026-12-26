//! `simulation.set`: values of shapes or of a resource written into a scenario, all of them or none.

use std::collections::{HashMap, HashSet};

use diacraft_bpsim::{Key, Name, Needs, Problem, Simulation, Value as Given};
use diacraft_doc::Document;
use diacraft_sim::TimeUnit;
use serde_json::{Value, json};

use super::{edit, first_scenario, ids_of, params};
use crate::Session;
use crate::cmd::optional_text;
use crate::cmd::params::{optional_whole, target_page};
use crate::error::{Result, bad, shown};
use crate::solutions::process::graph::ProcessGraph;
use crate::solutions::process::simulation::rows;
use crate::solutions::process::simulation::takes::{Links, Takes};
use crate::solutions::process::simulation::words;
use crate::undo_label;

const ID: &str = "simulation.set";

/// What the values are given to.
enum Target {
    Resource(u32),
    Shapes { page: u32, ids: Vec<u32> },
}

/// A value of the call, `None` for a `null`, which takes the scenario's own out.
enum Wanted {
    Clear,
    Value(Given),
    Needs(Needs),
}

/// What a call gives, read and held to its bounds before anything is changed.
struct Call {
    scenario: String,
    base: TimeUnit,
    values: Vec<(Name, Wanted)>,
    /// The numbers and names of the drawing's resources.
    resources: Vec<(u32, String)>,
}

pub(super) fn set(s: &mut Session, p: &Value) -> Result<Value> {
    let given: Vec<(Name, &Value)> = Name::ALL.into_iter().filter_map(|name| p.get(name.word()).map(|value| (name, value))).collect();
    if given.is_empty() {
        let names: Vec<&str> = Name::ALL.iter().map(|name| name.word()).collect();
        return Err(bad(ID, format!("give at least one of {}", names.join(", "))));
    }
    let named = optional_text(p, "scenario", ID)?;
    let target = target_of(s, p)?;
    edit(s, undo_label::SIMULATION_VALUES, ID, |doc, simulation| {
        let scenario = scenario_for(simulation, named)?;
        let base = simulation.settings(&scenario).map_or(TimeUnit::Minute, |settings| settings.time_unit);
        let resources = rows::resources(doc);
        let read = |(name, value): &(Name, &Value)| wanted(*name, value, base, &resources).map(|wanted| (*name, wanted));
        let values = given.iter().map(read).collect::<Result<Vec<_>>>()?;
        let call = Call { scenario, base, values, resources };
        let changed = match &target {
            Target::Resource(number) => set_resource(simulation, &call, *number)?,
            Target::Shapes { page, ids } => set_shapes(doc, simulation, &call, *page, ids)?,
        };
        Ok((json!({ "scenario": call.scenario, "changed": changed }), changed))
    })
}

fn target_of(s: &Session, p: &Value) -> Result<Target> {
    let resource = optional_whole(p, "resource", ID)?;
    let has_ids = p.get("ids").is_some_and(|ids| !ids.is_null());
    match (resource, has_ids) {
        (Some(number), false) => Ok(Target::Resource(number)),
        (None, true) => {
            let ids = ids_of(p, ID)?;
            let page = target_page(s, p, &ids, ID)?;
            Ok(Target::Shapes { page, ids })
        }
        _ => Err(bad(ID, "give `ids` or `resource`, one of the two")),
    }
}

/// The scenario that is written: the one named, else the first, which is made when there is none.
fn scenario_for(simulation: &mut Simulation, named: Option<&str>) -> Result<String> {
    let refused = |problem: Problem| bad(ID, words::refusal(problem));
    let Some(id) = named else {
        return first_scenario(simulation).map_or_else(|| simulation.add_scenario(None, None).map_err(refused), Ok);
    };
    let head = simulation.scenarios().iter().find(|head| head.id == id).ok_or_else(|| refused(Problem::NoScenario(id.to_owned())))?;
    if head.output_of.is_some() {
        return Err(refused(Problem::Output(head.name.clone())));
    }
    Ok(head.id.clone())
}

fn wanted(name: Name, given: &Value, base: TimeUnit, resources: &[(u32, String)]) -> Result<Wanted> {
    if given.is_null() {
        return Ok(Wanted::Clear);
    }
    if name != Name::Needs {
        return params::value_of(name, given, base, ID).map(Wanted::Value);
    }
    let needs = params::needs(given, ID)?;
    let mut met = HashSet::new();
    for need in &needs.of {
        let Some((_, called)) = resources.iter().find(|(number, _)| *number == need.resource) else {
            return Err(bad(ID, format!("The drawing has no resource {}.", need.resource)));
        };
        if !met.insert(need.resource) {
            return Err(bad(ID, format!("{} is named twice.", shown(called))));
        }
    }
    Ok(Wanted::Needs(needs))
}

fn set_resource(simulation: &mut Simulation, call: &Call, number: u32) -> Result<bool> {
    if !call.resources.iter().any(|(listed, _)| *listed == number) {
        return Err(bad(ID, format!("The drawing has no resource {number}.")));
    }
    let takes = Takes::of_resource();
    let key = Key::Resource(number).to_string();
    let mut changed = false;
    for (name, wanted) in &call.values {
        let done = match wanted {
            Wanted::Clear => simulation.clear(&call.scenario, &key, *name),
            Wanted::Value(value) if takes.has(*name) => simulation.set(&call.scenario, &key, value),
            Wanted::Value(_) | Wanted::Needs(_) => return Err(bad(ID, words::takes_no("A resource", *name))),
        };
        changed |= done.map_err(|problem| bad(ID, words::refusal(problem)))?;
    }
    Ok(changed)
}

fn set_shapes(doc: &Document, simulation: &mut Simulation, call: &Call, page: u32, ids: &[u32]) -> Result<bool> {
    let graph = ProcessGraph::read(doc, page).map_err(|problem| problem.into_engine(ID))?;
    let elements: HashMap<u32, usize> = graph.elements.iter().enumerate().map(|(at, element)| (element.shape, at)).collect();
    let flows: HashMap<u32, usize> = graph.flows.iter().enumerate().map(|(at, flow)| (flow.shape, at)).collect();
    let mut links = Links::new(doc);
    let mut met = HashSet::new();
    let mut changed = false;
    for id in ids.iter().copied().filter(|id| met.insert(*id)) {
        let element = elements.get(&id).and_then(|at| graph.elements.get(*at).map(|element| (*at, element)));
        let (takes, what) = if let Some((at, element)) = element {
            (Takes::of(&graph, &mut links, at), words::element_words(element.kind))
        } else if let Some(flow) = flows.get(&id).and_then(|at| graph.flows.get(*at)) {
            (Takes::of_flow(flow), words::flow_words(flow.kind))
        } else {
            crate::draw::require_shape(doc, page, id).map_err(|problem| problem.into_engine(ID))?;
            (Takes::default(), "This shape")
        };
        changed |= set_shape(doc, simulation, call, (page, id), takes, what)?;
    }
    Ok(changed)
}

/// Writes the values of the call for one shape, which takes `takes`. A `null` is taken on any shape, so that a value left over can be cleared.
fn set_shape(doc: &Document, simulation: &mut Simulation, call: &Call, of: (u32, u32), takes: Takes, what: &str) -> Result<bool> {
    let key = Key::Shape { page: of.0, id: of.1 }.to_string();
    let needs_asked = call.values.iter().any(|(name, _)| *name == Name::Needs);
    let responsible: Vec<u32> = if needs_asked {
        let named = rows::read(doc, of.0, of.1, call.base).responsible;
        let number = |name: &String| call.resources.iter().find(|(_, other)| other.to_lowercase() == name.to_lowercase()).map(|(number, _)| *number);
        named.iter().filter_map(number).collect()
    } else {
        Vec::new()
    };
    let mut changed = false;
    for (name, wanted) in &call.values {
        let done = match wanted {
            Wanted::Clear if *name == Name::Needs => simulation.set_needs(&call.scenario, of, None, &responsible),
            Wanted::Clear => simulation.clear(&call.scenario, &key, *name),
            _ if !takes.has(*name) => return Err(bad(ID, words::takes_no(what, *name))),
            Wanted::Value(value) => simulation.set(&call.scenario, &key, value),
            Wanted::Needs(needs) => simulation.set_needs(&call.scenario, of, Some(needs), &responsible),
        };
        changed |= done.map_err(|problem| bad(ID, words::refusal(problem)))?;
    }
    Ok(changed)
}
