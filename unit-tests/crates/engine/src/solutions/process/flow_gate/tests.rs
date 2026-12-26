//! Which kind a new connector is, what BPMN refuses of it, and what the question costs.

use serde_json::json;

use super::*;
use crate::Session;

fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let made = s.execute("shape.drop", &json!({ "master": master, "page": 1, "x": x, "y": y })).unwrap_or_else(|e| panic!("{master}: {e}"));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

fn blank() -> Session {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    s
}

/// The word of the kind that a new connector between `ends` is, where BPMN forbids nothing; `None` for a plain connector.
fn word_of(s: &Session, ends: [Option<u32>; 2]) -> Option<&'static str> {
    new_flow(s.document().unwrap(), 1, ends, true).unwrap().kind.map(FlowKind::word)
}

#[test]
fn the_ends_say_the_kind() {
    let mut s = blank();
    let task = drop_at(&mut s, "bpmn.task", 2.0, 2.0);
    let other = drop_at(&mut s, "bpmn.task", 5.0, 2.0);
    let note = drop_at(&mut s, "bpmn.text-annotation", 5.0, 5.0);
    let plain = drop_at(&mut s, "rectangle", 8.0, 2.0);
    assert_eq!(word_of(&s, [Some(task), Some(other)]), Some("sequence"));
    assert_eq!(word_of(&s, [Some(task), Some(note)]), Some("association"));
    assert_eq!(word_of(&s, [Some(note), None]), Some("association"), "a note fits a loose end");
    assert_eq!(word_of(&s, [Some(task), Some(plain)]), None);
    assert_eq!(word_of(&s, [None, Some(plain)]), None);
    assert_eq!(word_of(&s, [None, None]), Some("sequence"), "the page holds elements");
}

/// Two elements that BPMN joins by no flow: the refusal holds the flow, and without the check it is a sequence flow whose notes say what it breaks.
#[test]
fn two_shapes_that_no_flow_joins_are_refused_and_without_the_check_noted() {
    let mut s = blank();
    let end = drop_at(&mut s, "bpmn.end-event", 2.0, 2.0);
    let start = drop_at(&mut s, "bpmn.start-event", 5.0, 2.0);
    let doc = s.document().unwrap();
    let ends = [Some(end), Some(start)];
    let problem = new_flow(doc, 1, ends, true).unwrap_err();
    let refusal = problem.forbidden.expect("the refusal holds the flow");
    assert_eq!((refusal.kind, refusal.from, refusal.to), (FlowKind::Sequence, Some(end), Some(start)));
    let flow = new_flow(doc, 1, ends, false).unwrap();
    assert_eq!((flow.kind, flow.notes), (Some(FlowKind::Sequence), vec![problem.message]));
}

/// A shape that a command has just made beside another is in its source's pool, also where it hangs over the edge of the pool.
#[test]
fn a_shape_just_made_stands_where_its_source_stands() {
    let mut s = blank();
    s.execute("shape.drop", &json!({ "master": "bpmn.pool", "stencil": "bpmn", "page": 1, "x": 5, "y": 6 })).unwrap();
    let lane = s.execute("swimlane.info", &json!({ "page": 1 })).unwrap()["structures"][0]["lanes"][0]["id"].clone();
    let inside = drop_at(&mut s, "bpmn.task", 4.0, 6.0);
    s.execute("container.add_member", &json!({ "ids": [inside], "container": lane })).unwrap();
    let outside = drop_at(&mut s, "bpmn.task", 4.0, 2.0);
    let doc = s.document().unwrap();
    let graph = ProcessGraph::read(doc, 1).unwrap();
    let at = |id| Joined::of_shape(&graph, doc, 1, id).unwrap();
    let pool_of = |id| graph.elements.iter().find(|element| element.shape == id).unwrap().pool;
    assert!(pool_of(inside).is_some() && pool_of(outside).is_none(), "one task is in the pool");
    let (Joined::Fresh(made), true) = just_made(&graph, at(inside), at(outside)) else { panic!("the new shape is an element outside the pool") };
    assert_eq!(made.pool, pool_of(inside));
    assert_eq!(word_of(&s, [Some(inside), Some(outside)]), Some("message"));
    let flow = flow_to_new_shape(doc, 1, inside, outside, true).unwrap();
    assert_eq!((flow.kind, flow.notes), (Some(FlowKind::Sequence), vec![OUTSIDE_THE_POOL.to_owned()]));
}

#[test]
fn an_end_in_a_group_is_at_the_element_that_the_group_is_in() {
    let mut s = blank();
    let task = drop_at(&mut s, "bpmn.task", 2.0, 2.0);
    let doc = s.document().unwrap();
    let reader = Reader::new(doc);
    let at = require_shape_indexed(doc, 1, task).unwrap();
    let member = doc.shape(&at).unwrap().children.iter().next().unwrap().id;
    assert!(is_in_an_element(&reader, 1, member).unwrap());
}

/// Two rectangles that a plain connector joins: no question about them reads the page as a process, which reads each `Connect` row of it.
#[test]
fn a_page_without_bpmn_shapes_is_not_read_as_a_process() {
    let mut s = blank();
    let (from, to) = (drop_at(&mut s, "rectangle", 2.0, 2.0), drop_at(&mut s, "rectangle", 5.0, 2.0));
    let params = json!({ "from": { "id": from }, "to": { "id": to }, "page": 1 });
    let line = u32::try_from(s.execute("connector.add", &params).unwrap()["id"].as_u64().unwrap()).unwrap();
    let doc = s.document().unwrap();
    crate::tally::draw::reset();
    assert_eq!(new_flow(doc, 1, [Some(from), Some(to)], true).unwrap().kind, None);
    assert_eq!(new_flow(doc, 1, [None, None], true).unwrap().kind, None);
    assert_eq!(flow_to_new_shape(doc, 1, from, to, true).unwrap().kind, None);
    let quiet: Vec<String> = Vec::new();
    assert_eq!(moved_end(doc, 1, line, Which::End, Some(from), true).unwrap(), quiet);
    let done = turned(doc, 1, &[line], true).unwrap();
    assert!(done.forbidden.is_empty() && done.notes.is_empty());
    split(doc, 1, line, to, true).unwrap();
    assert!(joined_from(doc, 1, from)(to));
    assert_eq!(crate::tally::draw::connect_rows_read(), 0);
    assert!(ProcessGraph::read(doc, 1).unwrap().flows.is_empty());
    assert_ne!(crate::tally::draw::connect_rows_read(), 0, "a page read as a process is counted");
}

/// The words of a refusal are an error with the check, and a note without it.
#[test]
fn a_refusal_is_an_error_or_a_note() {
    let mut s = blank();
    let end = drop_at(&mut s, "bpmn.end-event", 2.0, 2.0);
    let task = drop_at(&mut s, "bpmn.task", 5.0, 2.0);
    let refusal = new_flow(s.document().unwrap(), 1, [Some(end), Some(task)], true).unwrap_err().forbidden.unwrap();
    assert_eq!(passed(Err(refusal), true).unwrap_err().forbidden, Some(refusal));
    assert_eq!(passed(Err(refusal), false).unwrap(), [refusal.reason.words()]);
    for check in [true, false] {
        assert!(passed(Ok(()), check).unwrap().is_empty());
    }
}
