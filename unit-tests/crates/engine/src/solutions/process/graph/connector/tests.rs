use std::sync::Arc;

use diacraft_bpmn::model::{Condition, Direction};
use diacraft_doc::{Document, Owner, Shape, ShapeType};
use serde_json::json;

use super::*;
use crate::Session;
use crate::draw::shape_mut;
use crate::solutions::process::graph::ProcessGraph;
use crate::solutions::process::graph::tests::{
    at, connect, data, drop_at, flow, graph_of, id_at, join, put, put_connect, run, session, set_data, text,
};
use crate::solutions::process::words::Word;

/// Two tasks and a flow of the master `master` from the first to the second.
fn two_tasks(master: &str) -> (Session, [u32; 2], u32) {
    let mut s = session();
    let tasks = [drop_at(&mut s, "task", 2.0, 5.0), drop_at(&mut s, "task", 5.0, 5.0)];
    let flow = join(&mut s, master, tasks[0], tasks[1]);
    (s, tasks, flow)
}

fn reached(graph: &ProcessGraph, id: u32) -> Option<Reached> {
    Some(Reached { element: Some(at(graph, id)), shape: id })
}

fn read(doc: &Document) -> ProcessGraph {
    ProcessGraph::read(doc, 1).unwrap()
}

#[test]
fn each_master_of_a_flow_is_of_its_kind_and_reaches_its_two_ends() {
    for (master, kind) in [
        ("sequence-flow", LinkKind::Sequence(Condition::None)),
        ("message-flow", LinkKind::Message),
        ("association", LinkKind::Association(Direction::None)),
        ("data-association", LinkKind::Association(Direction::One)),
    ] {
        let (s, [from, to], id) = two_tasks(master);
        let graph = graph_of(&s);
        let found = flow(&graph, id);
        assert_eq!((found.kind, found.from, found.to, found.odd_words), (kind, reached(&graph, from), reached(&graph, to), false), "{master}");
        assert_eq!((graph.elements.len(), graph.flows.len(), graph.plain_lines), (2, 1, 0), "{master} is no element and no plain line");
    }
}

#[test]
fn each_condition_and_each_direction_is_read() {
    let (mut s, _, id) = two_tasks("sequence-flow");
    for condition in Condition::ITEMS {
        set_data(&mut s, id, "BpmnConditionType", condition.word());
        assert_eq!(flow(&graph_of(&s), id).kind, LinkKind::Sequence(*condition));
    }
    let (mut s, _, id) = two_tasks("association");
    for direction in Direction::ITEMS {
        set_data(&mut s, id, "BpmnDirection", direction.word());
        assert_eq!(flow(&graph_of(&s), id).kind, LinkKind::Association(*direction));
    }
    // A menu turns one kind of flow into another by the row alone.
    set_data(&mut s, id, "BpmnConnectingObjectType", "Message Flow");
    assert_eq!(flow(&graph_of(&s), id).kind, LinkKind::Message);
}

#[test]
fn a_word_that_is_no_item_gives_the_first_item_and_is_odd() {
    let (s, _, id) = two_tasks("sequence-flow");
    for row in ["BpmnConnectingObjectType", "BpmnConditionType"] {
        let mut doc = s.document().unwrap().clone();
        put(&mut doc, id, &data(row), text("Orbit"));
        let graph = read(&doc);
        assert_eq!((flow(&graph, id).kind, flow(&graph, id).odd_words), (LinkKind::Sequence(Condition::None), true), "{row}");
    }
}

#[test]
fn the_name_of_a_flow_is_the_text_on_it() {
    let (mut s, _, id) = two_tasks("sequence-flow");
    run(&mut s, "shape.set_text", json!({"id": id, "text": "Yes"}));
    assert_eq!(flow(&graph_of(&s), id).name, "Yes");
}

#[test]
fn an_end_glued_to_a_pool_or_to_its_heading_reaches_the_pool() {
    let mut s = session();
    let (pool, task) = (drop_at(&mut s, "pool", 5.0, 3.0), drop_at(&mut s, "task", 5.0, 9.0));
    let id = drop_at(&mut s, "message-flow", 1.0, 1.0);
    run(&mut s, "connector.reconnect", json!({"id": id, "end": "begin", "target": {"id": task}, "bpmn_check": false}));
    // No command glues an end to the whole of a pool, but a file may hold such an end.
    let mut doc = s.document().unwrap().clone();
    put_connect(&mut doc, connect(id, "EndX", pool, "PinX"), true);
    let graph = read(&doc);
    assert_eq!(flow(&graph, id).to, reached(&graph, pool));
    // A pool of another program may be a group whose heading is a member, with an end on it.
    let heading = 900;
    let place = doc.find_shape(Owner::Page(1), pool).unwrap().path;
    let frame = shape_mut(&mut doc, 1, &place).unwrap();
    frame.kind = ShapeType::Group;
    frame.children.push(Arc::new(Shape { kind: ShapeType::Shape, ..Shape::new(heading) }));
    put_connect(&mut doc, connect(id, "EndX", heading, "PinX"), true);
    let graph = read(&doc);
    assert_eq!(flow(&graph, id).to, Some(Reached { element: Some(at(&graph, pool)), shape: heading }));
}

#[test]
fn an_end_glued_to_a_plain_shape_reaches_no_element_and_a_loose_one_nothing() {
    let mut s = session();
    let task = drop_at(&mut s, "task", 2.0, 5.0);
    let plain = id_at(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 5.0, "y": 5.0})), "id");
    let id = join(&mut s, "sequence-flow", task, plain);
    let graph = graph_of(&s);
    assert_eq!((flow(&graph, id).from, flow(&graph, id).to), (reached(&graph, task), Some(Reached { element: None, shape: plain })));
    assert_eq!(graph.outgoing(at(&graph, task)), [0]);
    run(&mut s, "connector.reconnect", json!({"id": id, "end": "end", "target": {"x": 7.0, "y": 8.0}}));
    assert_eq!(flow(&graph_of(&s), id).to, None, "loose");
    let mut doc = s.document().unwrap().clone();
    put_connect(&mut doc, connect(id, "EndX", 9_999, "PinX"), true);
    assert_eq!(flow(&read(&doc), id).to, None, "glued to a shape that is not on the page");
}

#[test]
fn the_first_record_of_an_end_counts() {
    let (s, [first, second], id) = two_tasks("sequence-flow");
    for (is_first, wanted) in [(false, first), (true, second)] {
        let mut doc = s.document().unwrap().clone();
        put_connect(&mut doc, connect(id, "BeginX", second, "PinX"), is_first);
        let graph = read(&doc);
        assert_eq!(flow(&graph, id).from, reached(&graph, wanted), "the record of the second task is the first: {is_first}");
    }
}

#[test]
fn a_flow_glued_to_itself_reaches_no_element() {
    let (s, _, id) = two_tasks("sequence-flow");
    let mut doc = s.document().unwrap().clone();
    put_connect(&mut doc, connect(id, "BeginX", id, "PinX"), true);
    let graph = read(&doc);
    assert_eq!(flow(&graph, id).from, Some(Reached { element: None, shape: id }));
    assert_eq!(graph.in_flow_order().len(), 2);
}

#[test]
fn a_connector_without_a_kind_is_a_plain_line_and_no_flow() {
    let (mut s, [from, to], _) = two_tasks("sequence-flow");
    run(&mut s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}}));
    let graph = graph_of(&s);
    assert_eq!((graph.flows.len(), graph.plain_lines), (1, 1));
    assert_eq!(graph.outgoing(at(&graph, from)), [0], "a plain line leads nowhere");
}
