//! The question a person's drag asks: the words of the commands' refusal, asked without changing anything, and what it reads.

use serde_json::json;

use super::*;
use crate::Session;
use crate::stencil::find_master;

const OUT_OF_END: &str = "No sequence flow leaves an end event. For a message to another pool, set its result to Message and draw a message flow.";

fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let made = s.execute("shape.drop", &json!({ "master": master, "page": 1, "x": x, "y": y })).unwrap_or_else(|e| panic!("{master}: {e}"));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

fn blank() -> Session {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    s
}

fn master(id: &str) -> DropMaster<'static> {
    DropMaster::Stock(find_master(id).unwrap_or_else(|| panic!("no master {id}")))
}

#[test]
fn a_new_flow_that_the_commands_refuse_has_their_words() {
    let mut s = blank();
    let end = drop_at(&mut s, "bpmn.end-event", 2.0, 2.0);
    let task = drop_at(&mut s, "bpmn.task", 5.0, 2.0);
    let doc = s.document().unwrap();
    let ask = FlowAsk::on(1);
    assert!(!ask.has_read(), "nothing is read before a question");
    assert_eq!(ask.new_flow(doc, [Some(end), Some(task)]), Some(OUT_OF_END));
    assert!(ask.has_read());
    assert_eq!(ask.new_flow(doc, [Some(task), Some(end)]), None, "the other way round is a sequence flow");
}

#[test]
fn a_question_about_plain_shapes_reads_no_page() {
    let mut s = blank();
    let first = drop_at(&mut s, "rectangle", 2.0, 2.0);
    let second = drop_at(&mut s, "rectangle", 5.0, 2.0);
    let ask = FlowAsk::on(1);
    assert!(!ask.concerns(s.document().unwrap(), [Some(first), Some(second)]));
    assert_eq!(ask.new_flow(s.document().unwrap(), [Some(first), Some(second)]), None);
    assert!(!ask.has_read());
}

#[test]
fn a_moved_end_is_asked_by_the_kind_of_the_flow_and_not_where_it_stands_already() {
    let mut s = blank();
    let start = drop_at(&mut s, "bpmn.start-event", 2.0, 4.0);
    let task = drop_at(&mut s, "bpmn.task", 5.0, 4.0);
    let end = drop_at(&mut s, "bpmn.end-event", 5.0, 2.0);
    let made = s.execute("connector.add", &json!({ "from": { "id": start }, "to": { "id": task }, "context": "tool" })).unwrap();
    let flow = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let doc = s.document().unwrap();
    let ask = FlowAsk::on(1);
    assert!(!ask.concerns_end(doc, flow, Which::Begin, start), "the end is at it already");
    assert_eq!(ask.moved_end(doc, flow, Which::Begin, end), Some(OUT_OF_END));
    assert_eq!(ask.moved_end(doc, flow, Which::End, end), None, "a start event leads to an end event");
}

/// What AutoConnect would refuse to make, asked of each master of a strip.
#[test]
fn a_master_that_autoconnect_would_refuse_has_the_words() {
    let mut s = blank();
    let end = drop_at(&mut s, "bpmn.end-event", 2.0, 2.0);
    let gateway = drop_at(&mut s, "bpmn.gateway", 2.0, 5.0);
    s.execute("shapedata.set", &json!({ "id": gateway, "row": "BpmnExclusiveType", "value": "Event" })).unwrap();
    let doc = s.document().unwrap();
    let ask = FlowAsk::on(1);
    assert_eq!(ask.new_shape(doc, end, master("bpmn.task")), Some(OUT_OF_END));
    let words = "An event-based gateway leads to catching events and Receive tasks only.";
    assert_eq!(ask.new_shape(doc, gateway, master("bpmn.gateway")), Some(words));
    assert_eq!(ask.new_shape(doc, gateway, master("bpmn.task")), None, "a task's type is set after it is made");
    assert_eq!(ask.new_shape(doc, gateway, master("bpmn.intermediate-event")), None);
    assert_eq!(ask.new_shape(doc, end, master("rectangle")), None, "no BPMN element: a plain connector");
}
