//! Which values each kind of element takes.

use diacraft_bpsim::Name;
use serde_json::json;

use super::*;
use crate::Session;
use crate::solutions::process::simulation::fixtures::{drop_on, join, run, session};

const ACTIVITY: [&str; 5] = ["arrivals", "interval", "time", "cost", "needs"];
const WITH_CONTENT: [&str; 3] = ["arrivals", "interval", "cost"];
const NOTHING: [&str; 0] = [];

fn set_data(s: &mut Session, id: u32, row: &str, value: &str) {
    run(s, "shapedata.set", json!({"id": id, "row": row, "value": value}));
}

/// The words of the names that the element whose shape is `id` takes.
fn words(s: &Session, id: u32) -> Vec<&'static str> {
    let doc = s.document().unwrap();
    let graph = ProcessGraph::read(doc, 1).unwrap();
    let element = graph.elements.iter().position(|element| element.shape == id).unwrap();
    Takes::of(&graph, &mut Links::new(doc), element).names().map(Name::word).collect()
}

#[test]
fn each_kind_of_event_takes_its_own_names() {
    let mut s = session();
    let start = drop_on(&mut s, 1, "start-event", 1.0, 1.0);
    let catching = drop_on(&mut s, 1, "intermediate-event", 3.0, 1.0);
    let throwing = drop_on(&mut s, 1, "intermediate-event", 5.0, 1.0);
    set_data(&mut s, throwing, "BpmnEventType", "Intermediate (Throwing)");
    let end = drop_on(&mut s, 1, "end-event", 7.0, 1.0);
    assert_eq!(words(&s, start), ["arrivals", "interval"]);
    assert_eq!(words(&s, catching), ["interval"]);
    assert_eq!(words(&s, throwing), NOTHING);
    assert_eq!(words(&s, end), NOTHING);
}

#[test]
fn an_event_on_the_edge_of_an_activity_takes_a_probability_too() {
    let mut s = session();
    let activity = drop_on(&mut s, 1, "expanded-sub-process", 5.0, 5.0);
    let event = drop_on(&mut s, 1, "intermediate-event", 5.0, 5.0);
    run(&mut s, "container.attach_edge", json!({"id": event, "container": activity, "edge": "bottom"}));
    assert_eq!(words(&s, event), ["probability", "interval"]);
    assert_eq!(words(&s, activity), ACTIVITY, "an event on the edge does not stand in it");
}

#[test]
fn an_activity_with_no_incoming_flow_takes_arrivals_and_an_interval() {
    let mut s = session();
    let start = drop_on(&mut s, 1, "start-event", 1.0, 5.0);
    let led = drop_on(&mut s, 1, "task", 3.0, 5.0);
    let alone = drop_on(&mut s, 1, "task", 3.0, 8.0);
    join(&mut s, start, led);
    assert_eq!(words(&s, led), ["time", "cost", "needs"]);
    assert_eq!(words(&s, alone), ACTIVITY);
}

#[test]
fn a_sub_process_has_content_by_what_stands_in_it_or_on_the_page_it_leads_to() {
    let mut s = session();
    let empty = drop_on(&mut s, 1, "sub-process", 1.0, 1.0);
    let to_empty = drop_on(&mut s, 1, "sub-process", 1.0, 3.0);
    let to_full = drop_on(&mut s, 1, "sub-process", 1.0, 5.0);
    let call = drop_on(&mut s, 1, "task", 1.0, 7.0);
    set_data(&mut s, call, "BpmnBoundaryType", "Call");
    run(&mut s, "page.add", json!({"name": "Empty"}));
    let full = run(&mut s, "page.add", json!({"name": "Full"}))["id"].as_u64().unwrap();
    drop_on(&mut s, u32::try_from(full).unwrap(), "task", 3.0, 3.0);
    for (id, to) in [(to_empty, "Empty"), (to_full, "Full"), (call, "Full")] {
        run(&mut s, "hyperlink.add", json!({"page": 1, "ids": [id], "links": [{"sub_address": to}]}));
    }
    assert_eq!(words(&s, empty), ACTIVITY);
    assert_eq!(words(&s, to_empty), ACTIVITY);
    assert_eq!(words(&s, to_full), WITH_CONTENT);
    assert_eq!(words(&s, call), ACTIVITY, "a call activity has no content");
}

#[test]
fn an_expanded_sub_process_has_content_when_a_flow_object_stands_in_it() {
    let mut s = session();
    let full = drop_on(&mut s, 1, "expanded-sub-process", 5.0, 5.0);
    let inside = drop_on(&mut s, 1, "task", 5.0, 5.0);
    run(&mut s, "container.add_member", json!({"ids": [inside], "container": full}));
    let bare = drop_on(&mut s, 1, "expanded-sub-process", 15.0, 5.0);
    assert_eq!(words(&s, full), WITH_CONTENT);
    assert_eq!(words(&s, inside), ACTIVITY);
    assert_eq!(words(&s, bare), ACTIVITY);
}

#[test]
fn what_is_no_activity_and_no_event_takes_nothing() {
    let mut s = session();
    let gateway = drop_on(&mut s, 1, "gateway", 1.0, 1.0);
    let data = drop_on(&mut s, 1, "data-object", 3.0, 1.0);
    let note = drop_on(&mut s, 1, "text-annotation", 5.0, 1.0);
    for id in [gateway, data, note] {
        assert_eq!(words(&s, id), NOTHING, "{id}");
    }
}

#[test]
fn a_sequence_flow_takes_a_probability_and_another_flow_none() {
    let mut s = session();
    let (from, to) = (drop_on(&mut s, 1, "task", 1.0, 1.0), drop_on(&mut s, 1, "task", 4.0, 1.0));
    let sequence = join(&mut s, from, to);
    let message = drop_on(&mut s, 1, "message-flow", 1.0, 3.0);
    let graph = ProcessGraph::read(s.document().unwrap(), 1).unwrap();
    let takes = |id: u32| Takes::of_flow(graph.flows.iter().find(|flow| flow.shape == id).unwrap()).names().map(Name::word).collect::<Vec<_>>();
    assert_eq!(takes(sequence), ["probability"]);
    assert_eq!(takes(message), NOTHING);
}

#[test]
fn a_resource_takes_a_cost_a_quantity_and_a_cost_per_time_unit() {
    assert_eq!(Takes::of_resource().names().map(Name::word).collect::<Vec<_>>(), ["cost", "quantity", "unit_cost"]);
}
