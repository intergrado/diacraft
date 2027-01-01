//! `bpmn.graph`, a query: what process a page holds (`docs/commands/diagrams.md`, "The process of a BPMN page").

use diacraft_bpmn::model::{Direction, Gateway, LinkKind, Position, Repeats, Task, Trigger};
use serde_json::{Map, Value, json};

use crate::Session;
use crate::cmd::params::page_or_first;
use crate::cmd::{CommandSpec, has_document};
use crate::draw::subprocess::SubProcessLink;
use crate::error::Result;
use crate::solutions::process::graph::{Boundary, Connector, Element, ElementKind, ProcessGraph, Reached};
use crate::solutions::process::words::Word;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        query "bpmn.graph",
        "BPMN Process",
        [],
        None,
        "page: whole number, optional, the id of the page (default: the first page that is not a background). Answers {page, elements, flows, pools, order, plain_lines}, each shape by its id. \
         Each element is {shape, kind, name, pool, lane, scope, attached_to, subprocess}, each flow {shape, kind, name, from, to, condition} and each pool {shape, name, lanes}. Its order lists the events, \
         activities and gateways as the process flows, and plain_lines counts the connectors that are no BPMN flow",
        has_document,
        graph
    )]
}

fn graph(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "bpmn.graph";
    let page = page_or_first(s, p, ID)?;
    let graph = ProcessGraph::read(s.document_or(ID)?, page).map_err(|e| e.into_engine(ID))?;
    let lanes = |of: &[usize]| -> Vec<u32> { of.iter().filter_map(|lane| graph.lanes.get(*lane)).map(|lane| lane.shape).collect() };
    let pools: Vec<Value> = graph.pools.iter().map(|pool| json!({"shape": pool.shape, "name": pool.name, "lanes": lanes(&pool.lanes)})).collect();
    Ok(json!({
        "page": page,
        "elements": graph.elements.iter().map(|element| element_json(&graph, element)).collect::<Vec<Value>>(),
        "flows": graph.flows.iter().map(|flow| flow_json(&graph, flow)).collect::<Vec<Value>>(),
        "pools": pools,
        "order": graph.in_flow_order().into_iter().filter_map(|element| shape_of(&graph, element)).collect::<Vec<u32>>(),
        "plain_lines": graph.plain_lines,
    }))
}

/// The `ID` of the shape of the element at `element`.
fn shape_of(graph: &ProcessGraph, element: usize) -> Option<u32> {
    graph.elements.get(element).map(|element| element.shape)
}

fn element_json(graph: &ProcessGraph, element: &Element) -> Value {
    let mut told = Map::new();
    told.insert("shape".to_owned(), json!(element.shape));
    tell_kind(&mut told, element.kind);
    told.insert("name".to_owned(), json!(element.name));
    told.insert("pool".to_owned(), json!(element.pool.and_then(|pool| graph.pools.get(pool)).map(|pool| pool.shape)));
    told.insert("lane".to_owned(), json!(element.lane.and_then(|lane| graph.lanes.get(lane)).map(|lane| lane.shape)));
    told.insert("scope".to_owned(), json!(element.scope.and_then(|scope| shape_of(graph, scope))));
    told.insert("attached_to".to_owned(), json!(element.attached_to.and_then(|activity| shape_of(graph, activity))));
    tell_subprocess(&mut told, element.subprocess);
    tell_when(&mut told, "member", element.is_member);
    tell_when(&mut told, "odd_words", element.odd_words);
    Value::Object(told)
}

fn flow_json(graph: &ProcessGraph, flow: &Connector) -> Value {
    // An end glued to a shape that is in no element names that shape, which `elements` does not list.
    let end = |end: Option<Reached>| end.map(|end| end.element.and_then(|element| shape_of(graph, element)).unwrap_or(end.shape));
    let (kind, condition) = match flow.kind {
        LinkKind::Sequence(condition) => ("sequence_flow", Some(condition.word())),
        LinkKind::Message => ("message_flow", None),
        LinkKind::Association(_) | LinkKind::Data => ("association", None),
    };
    let mut told = Map::new();
    told.insert("shape".to_owned(), json!(flow.shape));
    told.insert("kind".to_owned(), json!(kind));
    told.insert("name".to_owned(), json!(flow.name));
    told.insert("from".to_owned(), json!(end(flow.from)));
    told.insert("to".to_owned(), json!(end(flow.to)));
    told.insert("condition".to_owned(), json!(condition));
    if let LinkKind::Association(direction) = flow.kind {
        tell_unusual(&mut told, "direction", direction, Direction::None);
    }
    tell_when(&mut told, "odd_words", flow.odd_words);
    Value::Object(told)
}

/// Tells the kind in a word of our own, and beside it what the kind rows say that is not usual for it.
fn tell_kind(told: &mut Map<String, Value>, kind: ElementKind) {
    let word = match kind {
        ElementKind::Event { position, .. } => match position {
            Position::Start | Position::StartNonInterrupting => "start_event",
            Position::Intermediate | Position::IntermediateNonInterrupting | Position::IntermediateThrowing => "intermediate_event",
            Position::End => "end_event",
        },
        ElementKind::Task { .. } => "task",
        ElementKind::SubProcess { boundary: Boundary::Call, .. } => "call_activity",
        ElementKind::SubProcess { .. } => "sub_process",
        ElementKind::Gateway { gateway, .. } => match gateway {
            Gateway::Exclusive => "exclusive_gateway",
            Gateway::EventBased => "event_gateway",
            Gateway::Inclusive => "inclusive_gateway",
            Gateway::Parallel => "parallel_gateway",
            Gateway::Complex => "complex_gateway",
            Gateway::ExclusiveEventStart => "exclusive_event_start_gateway",
            Gateway::ParallelEventStart => "parallel_event_start_gateway",
        },
        ElementKind::Data => "data_object",
        ElementKind::Store => "data_store",
        ElementKind::Message => "message",
        ElementKind::Annotation => "text_annotation",
        ElementKind::Group => "group",
        ElementKind::Pool => "pool",
        ElementKind::Lane => "lane",
        ElementKind::Unknown => "unknown",
    };
    told.insert("kind".to_owned(), json!(word));
    match kind {
        ElementKind::Event { position, trigger } => {
            if !matches!(position, Position::Start | Position::Intermediate | Position::End) {
                told.insert("event_type".to_owned(), json!(position.word()));
            }
            tell_unusual(told, "trigger", trigger, Trigger::None);
        }
        ElementKind::Task { task, repeats, for_compensation } => {
            tell_unusual(told, "task_type", task, Task::Plain);
            tell_unusual(told, "loop", repeats, Repeats::No);
            tell_when(told, "compensation", for_compensation);
        }
        ElementKind::SubProcess { is_expanded, boundary, repeats, for_compensation, is_transaction, is_ad_hoc } => {
            tell_when(told, "expanded", is_expanded);
            if boundary != Boundary::Call {
                tell_unusual(told, "boundary", boundary, Boundary::Default);
            }
            tell_unusual(told, "loop", repeats, Repeats::No);
            tell_when(told, "compensation", for_compensation);
            tell_when(told, "transaction", is_transaction);
            tell_when(told, "ad_hoc", is_ad_hoc);
        }
        ElementKind::Gateway { has_marker, .. } => tell_when(told, "marker", has_marker),
        _ => {}
    }
}

/// Tells the page that the shape leads to, and beside it a link that leads to none, in the words of `process.subprocesses`.
fn tell_subprocess(told: &mut Map<String, Value>, link: SubProcessLink) {
    let (page, state) = match link {
        SubProcessLink::Page(page) => (Some(page), None),
        SubProcessLink::Document => (None, Some("document")),
        SubProcessLink::Missing => (None, Some("missing")),
        SubProcessLink::None => (None, None),
    };
    told.insert("subprocess".to_owned(), json!(page));
    if let Some(state) = state {
        told.insert("subprocess_state".to_owned(), json!(state));
    }
}

/// Tells the word of a row under `key` when it is not the `usual` one.
fn tell_unusual<T: Word + PartialEq>(told: &mut Map<String, Value>, key: &str, item: T, usual: T) {
    if item != usual {
        told.insert(key.to_owned(), json!(item.word()));
    }
}

/// Tells `key` as true when it is so.
fn tell_when(told: &mut Map<String, Value>, key: &str, is_so: bool) {
    if is_so {
        told.insert(key.to_owned(), json!(true));
    }
}
