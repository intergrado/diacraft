//! `simulation.values`: what each element and resource has in a scenario, and where each value comes from.

use std::collections::HashSet;

use diacraft_bpmn::model::{LinkKind, Position};
use diacraft_bpsim::Name;
use diacraft_doc::Document;
use diacraft_sim::{How, Needs};
use serde_json::{Map, Value, json};

use super::{first_scenario, ids_of, params};
use crate::Session;
use crate::cmd::optional_text;
use crate::cmd::params::{optional_whole, page_or_first, target_page};
use crate::error::{Result, bad};
use crate::solutions::process::graph::{Boundary, ElementKind, ProcessGraph};
use crate::solutions::process::simulation::held::{self, Held};
use crate::solutions::process::simulation::takes::{Links, Takes};
use crate::solutions::process::simulation::value::{Resolved, Source, Sourced, Unread, Values, resolve};

const ID: &str = "simulation.values";

/// The most elements one answer tells of, and the most values it names as not read.
const MOST: usize = 4_096;

/// What a call asks about.
struct Query {
    scenario: Option<String>,
    level: Option<u32>,
    resource: Option<u32>,
    ids: Option<HashSet<u32>>,
    pages: Vec<u32>,
    /// Whether the resources are answered too.
    resources: bool,
}

pub(super) fn values(s: &mut Session, p: &Value) -> Result<Value> {
    let query = query_of(s, p)?;
    let doc = s.document_or(ID)?;
    let read = |page: &u32| ProcessGraph::read(doc, *page).map_err(|problem| problem.into_engine(ID));
    let graphs = query.pages.iter().map(read).collect::<Result<Vec<_>>>()?;
    let pages: Vec<&ProcessGraph> = graphs.iter().collect();
    let found = resolve(doc, query.scenario.as_deref(), &pages, &mut Links::new(doc)).map_err(|problem| problem.into_engine(ID))?;
    if let Some(number) = query.resource.filter(|number| !found.resources.contains_key(number)) {
        return Err(bad(ID, format!("The drawing has no resource {number}.")));
    }
    let (mut listed, more) = elements_of(&query, &graphs, &found);
    if query.resources {
        listed.extend(resources_of(&query, &found));
    }
    let asked = |left: &&Unread| match (&query.ids, query.resource) {
        (_, Some(number)) => left.resource == Some(number),
        (Some(ids), None) => left.shape.is_some_and(|shape| ids.contains(&shape)),
        (None, None) => true,
    };
    let unread: Vec<Value> = found.unread.iter().filter(asked).take(MOST).map(unread_json).collect();
    Ok(json!({ "scenario": query.scenario, "values": listed, "unread": unread, "more": more }))
}

fn query_of(s: &Session, p: &Value) -> Result<Query> {
    let doc = s.document_or(ID)?;
    let level = optional_whole(p, "level", ID)?;
    if level.is_some_and(|level| !(1..=3).contains(&level)) {
        return Err(bad(ID, "`level` must be 1, 2 or 3"));
    }
    let resource = optional_whole(p, "resource", ID)?;
    let page = optional_whole(p, "page", ID)?;
    let ids = match p.get("ids") {
        None | Some(Value::Null) => None,
        Some(_) => Some(ids_of(p, ID)?),
    };
    if resource.is_some() && (ids.is_some() || page.is_some()) {
        return Err(bad(ID, "give `resource`, or `page` and `ids`, not both"));
    }
    let pages = match &ids {
        _ if resource.is_some() => Vec::new(),
        Some(ids) => vec![target_page(s, p, ids, ID)?],
        None if page.is_some() => vec![page_or_first(s, p, ID)?],
        None => doc.numbered_pages().map(|page| page.id).collect(),
    };
    let resources = resource.is_some() || (ids.is_none() && page.is_none());
    let ids = ids.map(|ids| ids.into_iter().collect());
    Ok(Query { scenario: asked_scenario(doc, p)?, level, resource, ids, pages, resources })
}

/// The scenario that is read: the one named, else the first that holds no results, if the drawing has one.
fn asked_scenario(doc: &Document, p: &Value) -> Result<Option<String>> {
    if let Some(named) = optional_text(p, "scenario", ID)? {
        return Ok(Some(named.to_owned()));
    }
    match Held::of(doc) {
        Held::Absent => Ok(None),
        Held::Unreadable(why) => Err(held::refusal(doc, why).into_engine(ID)),
        Held::Data(simulation) => Ok(first_scenario(&simulation)),
    }
}

/// The answers of the elements and flows asked about, and whether there are more than one answer holds.
fn elements_of(query: &Query, graphs: &[ProcessGraph], found: &Resolved) -> (Vec<Value>, bool) {
    let is_asked = |shape: u32, takes: Takes| query.ids.as_ref().map_or(takes != Takes::default(), |ids| ids.contains(&shape));
    let mut listed = Vec::new();
    for (graph, page) in graphs.iter().zip(&found.pages) {
        for ((element, takes), values) in graph.elements.iter().zip(&page.takes).zip(&page.elements) {
            if !is_asked(element.shape, *takes) {
                continue;
            }
            if listed.len() >= MOST {
                return (listed, true);
            }
            let catches = matches!(element.kind, ElementKind::Event { position: Position::Intermediate | Position::IntermediateNonInterrupting, .. });
            let head = head_of(Some(page.page), Some(element.shape), None, kind_word(element.kind));
            listed.push(answer(head, values, *takes, query.level, catches));
        }
        for (flow, share) in graph.flows.iter().zip(&page.flows) {
            let takes = Takes::of_flow(flow);
            if !is_asked(flow.shape, takes) {
                continue;
            }
            if listed.len() >= MOST {
                return (listed, true);
            }
            let kind = match flow.kind {
                LinkKind::Sequence(_) => "sequence_flow",
                LinkKind::Message => "message_flow",
                _ => "association",
            };
            let head = head_of(Some(page.page), Some(flow.shape), None, kind);
            let values = Values { probability: share.clone(), ..Values::default() };
            listed.push(answer(head, &values, takes, query.level, false));
        }
    }
    (listed, false)
}

fn resources_of(query: &Query, found: &Resolved) -> Vec<Value> {
    let asked = found.resources.iter().filter(|(number, _)| query.resource.is_none_or(|wanted| wanted == **number));
    asked
        .map(|(number, values)| {
            let head = head_of(None, None, Some(*number), "resource");
            answer(head, values, Takes::of_resource(), query.level, false)
        })
        .collect()
}

/// What an answer says first of what it tells.
fn head_of(page: Option<u32>, id: Option<u32>, resource: Option<u32>, kind: &str) -> Map<String, Value> {
    let entries = [("page", json!(page)), ("id", json!(id)), ("resource", json!(resource)), ("kind", json!(kind))];
    entries.into_iter().map(|(key, value)| (key.to_owned(), value)).collect()
}

/// `out` with each value it has, and with the names that are missing at `level`.
fn answer(mut out: Map<String, Value>, values: &Values, takes: Takes, level: Option<u32>, catches: bool) -> Value {
    out.insert("takes".to_owned(), json!(takes.names().map(Name::word).collect::<Vec<_>>()));
    put(&mut out, Name::Arrivals, values.arrivals.as_ref(), |value| json!(value));
    put(&mut out, Name::Probability, values.probability.as_ref(), |value| json!(value));
    put(&mut out, Name::Interval, values.interval.as_ref(), params::timing_json);
    put(&mut out, Name::Time, values.time.as_ref(), params::timing_json);
    put(&mut out, Name::Cost, values.cost.as_ref(), |value| json!(value));
    put(&mut out, Name::Needs, values.needs.as_ref(), needs_json);
    put(&mut out, Name::Quantity, values.quantity.as_ref(), |value| json!(value));
    put(&mut out, Name::UnitCost, values.unit_cost.as_ref(), |value| json!(value));
    if let Some(level) = level {
        out.insert("missing".to_owned(), json!(missing(values, takes, level, catches)));
    }
    Value::Object(out)
}

fn put<T>(out: &mut Map<String, Value>, name: Name, value: Option<&Sourced<T>>, told: impl Fn(&T) -> Value) {
    if let Some(found) = value {
        let from = match found.from {
            Source::Scenario => "scenario",
            Source::Inherited => "inherited",
            Source::Shape => "shape",
            Source::Default => "default",
        };
        out.insert(name.word().to_owned(), json!({ "value": told(&found.value), "from": from }));
    }
}

fn needs_json(needs: &Needs) -> Value {
    let listed: Vec<Value> = needs.of.iter().map(|need| json!({ "resource": need.resource.0, "quantity": need.quantity })).collect();
    match needs.how {
        How::All => json!({ "all": listed }),
        How::Any => json!({ "any": listed }),
    }
}

/// The names of the level and of those below it whose values come from a default alone. A value that means something when it is absent is not one.
fn missing(values: &Values, takes: Takes, level: u32, catches: bool) -> Vec<&'static str> {
    fn given<T>(value: Option<&Sourced<T>>) -> bool {
        value.is_some_and(|value| value.from != Source::Default)
    }
    let is_missing = |name: &Name| match name {
        Name::Arrivals => !given(values.arrivals.as_ref()) && !given(values.interval.as_ref()),
        Name::Probability => !given(values.probability.as_ref()),
        Name::Interval => !given(values.interval.as_ref()) && !given(values.arrivals.as_ref()) && !catches,
        Name::Time => !given(values.time.as_ref()),
        Name::Cost => !given(values.cost.as_ref()),
        Name::Needs => !given(values.needs.as_ref()),
        Name::Quantity => !given(values.quantity.as_ref()),
        Name::UnitCost => !given(values.unit_cost.as_ref()),
    };
    let level_of = |name: Name| match name {
        Name::Arrivals | Name::Probability => 1,
        Name::Interval | Name::Time => 2,
        Name::Cost | Name::Needs | Name::Quantity | Name::UnitCost => 3,
    };
    takes.names().filter(|name| level_of(*name) <= level && is_missing(name)).map(Name::word).collect()
}

/// The word an answer gives the kind of an element by.
fn kind_word(kind: ElementKind) -> &'static str {
    match kind {
        ElementKind::Event { position: Position::Start | Position::StartNonInterrupting, .. } => "start_event",
        ElementKind::Event { position: Position::Intermediate | Position::IntermediateNonInterrupting, .. } => "intermediate_event",
        ElementKind::Event { position: Position::IntermediateThrowing, .. } => "throwing_event",
        ElementKind::Event { position: Position::End, .. } => "end_event",
        ElementKind::Task { .. } => "task",
        ElementKind::SubProcess { boundary: Boundary::Call, .. } => "call_activity",
        ElementKind::SubProcess { .. } => "sub_process",
        ElementKind::Gateway { .. } => "gateway",
        ElementKind::Data => "data_object",
        ElementKind::Store => "data_store",
        ElementKind::Message => "message",
        ElementKind::Annotation => "text_annotation",
        ElementKind::Group => "group",
        ElementKind::Pool => "pool",
        ElementKind::Lane => "lane",
        ElementKind::Unknown => "unknown",
    }
}

fn unread_json(left: &Unread) -> Value {
    json!({ "page": left.page, "id": left.shape, "resource": left.resource, "parameter": left.parameter, "what": left.what })
}
