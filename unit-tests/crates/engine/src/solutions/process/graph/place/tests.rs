use diacraft_bpmn::model::Trigger;
use diacraft_doc::{Cell, CellAddr, Document, RowKey, Value};
use serde_json::json;

use super::*;
use crate::Session;
use crate::solutions::process::graph::tests::{at, connect, drop_at, element, graph_of, id_at, put, put_connect, run, session, set_data};
use crate::solutions::process::words::Word;

const EDGES: [&str; 4] = ["left", "right", "top", "bottom"];

/// The handle cells of an event glued to the point 1 of `#`.
const AT_THE_POINT: [(&str, &str); 2] = [("X", "PAR(PNT(#!Connections.X1,#!Connections.Y1))"), ("Y", "PAR(PNT(#!Connections.X1,#!Connections.Y1))")];

fn put_in(s: &mut Session, id: u32, container: u32) {
    run(s, "container.add_member", json!({"ids": [id], "container": container}));
}

fn attach(s: &mut Session, id: u32, container: u32, edge: &str) {
    run(s, "container.attach_edge", json!({"id": id, "container": container, "edge": edge}));
}

/// The lanes of the first pool of the page, as its commands tell them.
fn lanes_of(s: &mut Session) -> Vec<u32> {
    let told = run(s, "swimlane.info", json!({"page": 1}));
    told["structures"][0]["lanes"].as_array().unwrap().iter().map(|lane| id_at(lane, "id")).collect()
}

/// Writes the ties of the shape `id` by hand: each code with the shapes it names.
fn tie(doc: &mut Document, id: u32, ties: &[(u8, &[u32])]) {
    let calls: Vec<String> = ties
        .iter()
        .map(|(code, named)| format!("DEPENDSON({code}{})", named.iter().map(|to| format!(",Sheet.{to}!SheetRef()")).collect::<String>()))
        .collect();
    put(doc, id, &CellAddr::direct("Relationships"), Cell::with_formula(&format!("SUM({})", calls.join(",")), Some(Value::from_text("0"))));
}

fn read(doc: &Document) -> ProcessGraph {
    ProcessGraph::read(doc, 1).unwrap()
}

/// The shapes of the pool, the lane, the scope and the attachment of the element `id`.
fn place(graph: &ProcessGraph, id: u32) -> [Option<u32>; 4] {
    let of = element(graph, id);
    let shape = |place: Option<usize>| place.map(|place| graph.elements[place].shape);
    [of.pool.map(|pool| graph.pools[pool].shape), of.lane.map(|lane| graph.lanes[lane].shape), shape(of.scope), shape(of.attached_to)]
}

#[test]
fn an_element_in_a_lane_is_in_the_lane_and_in_its_pool_and_the_pool_names_its_lanes() {
    let mut s = session();
    let pool = drop_at(&mut s, "pool", 5.0, 5.0);
    let first = lanes_of(&mut s)[0];
    run(&mut s, "swimlane.insert", json!({"lane": first, "where": "after"}));
    let lanes = lanes_of(&mut s);
    assert_eq!(lanes.len(), 2);
    let (task, outside) = (drop_at(&mut s, "task", 5.0, 5.0), drop_at(&mut s, "task", 5.0, 10.5));
    put_in(&mut s, task, lanes[1]);
    run(&mut s, "shape.set_text", json!({"id": lanes[1], "text": "Clerk"}));
    let graph = graph_of(&s);
    assert_eq!(place(&graph, task), [Some(pool), Some(lanes[1]), None, None]);
    assert_eq!(place(&graph, outside), [None; 4], "what no frame holds is in the pool without a boundary");
    assert_eq!(place(&graph, pool), [Some(pool), None, None, None], "a frame is in its own pool");
    assert_eq!(graph.pools.iter().map(|pool| pool.shape).collect::<Vec<_>>(), [pool]);
    let named: Vec<(u32, &str)> = graph.pools[0].lanes.iter().map(|lane| (graph.lanes[*lane].shape, graph.lanes[*lane].name.as_str())).collect();
    assert_eq!(named.iter().map(|lane| lane.0).collect::<Vec<_>>(), lanes, "in the order of their list");
    assert_eq!(named[1].1, "Clerk");
}

#[test]
fn a_cross_functional_flowchart_round_bpmn_elements_is_a_pool_too() {
    let mut s = session();
    let made = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2}));
    let (frame, lane) = (id_at(&made, "frame"), u32::try_from(made["lanes"][1].as_u64().unwrap()).unwrap());
    assert!(graph_of(&s).pools.is_empty(), "a flowchart alone is no process");
    let task = drop_at(&mut s, "task", 4.0, 6.0);
    put_in(&mut s, task, lane);
    let graph = graph_of(&s);
    assert_eq!(place(&graph, task), [Some(frame), Some(lane), None, None]);
    assert_eq!((graph.pools.len(), graph.pools[0].lanes.len(), graph.elements.len()), (1, 2, 1));
}

/// A pool whose lane holds an expanded sub-process with a task in it.
fn nested() -> (Session, [u32; 4]) {
    let mut s = session();
    let pool = drop_at(&mut s, "pool", 5.0, 5.0);
    let lane = lanes_of(&mut s)[0];
    let sub_process = drop_at(&mut s, "expanded-sub-process", 5.0, 5.0);
    put_in(&mut s, sub_process, lane);
    let task = drop_at(&mut s, "task", 5.0, 5.0);
    put_in(&mut s, task, sub_process);
    (s, [pool, lane, sub_process, task])
}

#[test]
fn a_task_in_a_sub_process_in_a_lane_has_all_three() {
    let (s, [pool, lane, sub_process, task]) = nested();
    let graph = graph_of(&s);
    assert_eq!(place(&graph, task), [Some(pool), Some(lane), Some(sub_process), None]);
    assert_eq!(place(&graph, sub_process), [Some(pool), Some(lane), None, None], "a sub-process is in the scope outside itself");
    assert_eq!(graph.scope_on(at(&graph, task), Side::Incoming), Some(at(&graph, sub_process)));
    assert_eq!(graph.scope_on(at(&graph, sub_process), Side::Incoming), None);
}

#[test]
fn an_event_on_any_edge_of_a_sub_process_is_attached_to_it_and_in_its_scope() {
    let (mut s, [pool, lane, sub_process, _]) = nested();
    let events = EDGES.map(|edge| {
        let event = drop_at(&mut s, "intermediate-event", 5.0, 5.0);
        attach(&mut s, event, sub_process, edge);
        event
    });
    let graph = graph_of(&s);
    for (event, edge) in events.into_iter().zip(EDGES) {
        assert_eq!(place(&graph, event), [Some(pool), Some(lane), Some(sub_process), Some(sub_process)], "{edge}");
        assert_eq!(graph.on_edge_of(at(&graph, event)), Some(at(&graph, sub_process)), "{edge}");
    }
    // A task on an edge stands there and is no attached event.
    let mut s = session();
    let (sub_process, task) = (drop_at(&mut s, "expanded-sub-process", 5.0, 5.0), drop_at(&mut s, "task", 5.0, 5.0));
    attach(&mut s, task, sub_process, "left");
    assert_eq!(place(&graph_of(&s), task), [None, None, Some(sub_process), None]);
}

#[test]
fn the_flows_of_an_event_on_an_edge_run_outside_on_the_side_its_type_says() {
    let mut s = session();
    let (outer, inner) = (drop_at(&mut s, "expanded-sub-process", 5.0, 5.0), drop_at(&mut s, "expanded-sub-process", 5.0, 5.0));
    put_in(&mut s, inner, outer);
    let event = drop_at(&mut s, "start-event", 5.0, 5.0);
    attach(&mut s, event, inner, "left");
    let free = drop_at(&mut s, "start-event", 1.0, 1.0);
    for (position, incoming, outgoing) in [
        ("Start", outer, inner),
        ("Start (Non-Interrupting)", outer, inner),
        ("Intermediate", inner, outer),
        ("Intermediate (Non-Interrupting)", inner, outer),
        ("Intermediate (Throwing)", inner, outer),
        ("End", inner, outer),
    ] {
        set_data(&mut s, event, "BpmnEventType", position);
        let graph = graph_of(&s);
        let scopes = [Side::Incoming, Side::Outgoing].map(|side| graph.scope_on(at(&graph, event), side).map(|scope| graph.elements[scope].shape));
        assert_eq!(scopes, [Some(incoming), Some(outgoing)], "{position}");
        assert_eq!(graph.scope_on(at(&graph, free), Side::Incoming), None, "{position}");
    }
}

/// `Controls.Row_1.<cell>` of an event.
fn handle(cell: &str) -> CellAddr {
    CellAddr::in_row("Control", None, RowKey::name("Row_1"), cell)
}

/// Ties the text handle of `event` to the point 1 of `to` with a `Connect` row, and gives the handle's cells `formulas`, in which `#` is that shape.
fn glue_the_handle(doc: &mut Document, event: u32, to: u32, formulas: &[(&str, &str)]) {
    put_connect(doc, connect(event, "Controls.Row_1", to, "Connections.X1"), false);
    for (cell, formula) in formulas {
        put(doc, event, &handle(cell), Cell::with_formula(&formula.replace('#', &format!("Sheet.{to}")), Some(Value::from_text("0"))));
    }
}

/// An event whose handle is tied to a shape of the master `target` ([`glue_the_handle`]): the graph, the event and that shape.
fn by_the_handle(target: &str, formulas: &[(&str, &str)]) -> (ProcessGraph, u32, u32) {
    let mut s = session();
    let (to, event) = (drop_at(&mut s, target, 5.0, 5.0), drop_at(&mut s, "intermediate-event", 5.0, 5.4));
    let mut doc = s.document().unwrap().clone();
    glue_the_handle(&mut doc, event, to, formulas);
    (read(&doc), event, to)
}

#[test]
fn an_event_whose_handle_is_glued_to_an_activity_is_attached_to_it() {
    for target in ["task", "sub-process", "call-activity"] {
        let (graph, event, to) = by_the_handle(target, &AT_THE_POINT);
        assert_eq!(place(&graph, event), [None, None, None, Some(to)], "{target}: attached, and not inside it");
        assert_eq!(graph.on_edge_of(at(&graph, event)), None, "{target} has no edge of its own");
        assert_eq!(graph.glued_to(at(&graph, event)), Some(at(&graph, to)), "{target}");
    }
}

/// The edge says where the event is attached, and the graph still tells the activity that its handle is glued to.
#[test]
fn an_event_on_the_edge_of_a_sub_process_with_its_handle_glued_to_a_task_names_both() {
    let mut s = session();
    let (sub_process, task) = (drop_at(&mut s, "expanded-sub-process", 5.0, 5.0), drop_at(&mut s, "task", 10.0, 5.0));
    let event = drop_at(&mut s, "intermediate-event", 5.0, 5.0);
    attach(&mut s, event, sub_process, "left");
    let on_edge = graph_of(&s);
    assert_eq!(on_edge.glued_to(at(&on_edge, event)), None);
    let mut doc = s.document().unwrap().clone();
    glue_the_handle(&mut doc, event, task, &AT_THE_POINT);
    let graph = read(&doc);
    assert_eq!(place(&graph, event), [None, None, Some(sub_process), Some(sub_process)]);
    assert_eq!(graph.glued_to(at(&graph, event)), Some(at(&graph, task)));
    assert_eq!(graph.glued_to(at(&graph, task)), None, "only an event is attached");
}

#[test]
fn the_record_of_a_handle_without_its_two_formulas_attaches_nothing() {
    let [x, y] = AT_THE_POINT;
    let other_point = "PAR(PNT(#!Connections.X2,#!Connections.Y2))";
    let other_shape = "PAR(PNT(Sheet.999!Connections.X1,Sheet.999!Connections.Y1))";
    for (what, formulas) in [
        ("no formula", vec![]),
        ("X alone", vec![x]),
        ("Y alone", vec![y]),
        ("another point", vec![("X", other_point), ("Y", other_point)]),
        ("another shape", vec![("X", other_shape), ("Y", other_shape)]),
        ("a number", vec![("X", "Width*0.5"), ("Y", "0")]),
    ] {
        let (graph, event, _) = by_the_handle("task", &formulas);
        assert_eq!(place(&graph, event), [None; 4], "{what}");
    }
    for target in ["gateway", "expanded-sub-process", "data-object"] {
        let (graph, event, _) = by_the_handle(target, &AT_THE_POINT);
        assert_eq!(place(&graph, event)[3], None, "{target} takes no event by its handle");
    }
}

#[test]
fn a_lane_that_names_itself_as_its_list_is_held_by_no_pool_and_the_read_ends() {
    let mut s = session();
    let pool = drop_at(&mut s, "pool", 5.0, 5.0);
    let lane = lanes_of(&mut s)[0];
    let task = drop_at(&mut s, "task", 5.0, 5.0);
    put_in(&mut s, task, lane);
    assert_eq!(place(&graph_of(&s), task)[0], Some(pool));
    let mut doc = s.document().unwrap().clone();
    tie(&mut doc, lane, &[(1, &[task]), (5, &[lane])]);
    let graph = read(&doc);
    assert_eq!(place(&graph, task), [None; 4]);
    assert_eq!((graph.pools.len(), graph.pools[0].shape, graph.pools[0].lanes.len()), (1, pool, 0), "the pool lists no lane that is not in it");
}

#[test]
fn a_ring_of_sub_processes_holds_nothing_and_no_element_is_its_own_scope() {
    let mut s = session();
    let ring: Vec<u32> = (0..3).map(|_| drop_at(&mut s, "expanded-sub-process", 5.0, 5.0)).collect();
    let task = drop_at(&mut s, "task", 5.0, 5.0);
    let mut doc = s.document().unwrap().clone();
    for (place, id) in ring.iter().enumerate() {
        tie(&mut doc, *id, &[(4, &[ring[(place + 1) % 3]])]);
    }
    tie(&mut doc, task, &[(4, &[ring[0]])]);
    let graph = read(&doc);
    for id in ring.into_iter().chain([task]) {
        assert_eq!(place(&graph, id), [None; 4], "{id}");
    }
    assert_eq!(graph.in_flow_order().len(), 4);
}

#[test]
fn a_shape_that_more_than_64_others_hold_is_held_by_none() {
    let mut s = session();
    let chain: Vec<u32> = (0..70).map(|_| drop_at(&mut s, "task", 5.0, 5.0)).collect();
    let sub_process = drop_at(&mut s, "expanded-sub-process", 5.0, 5.0);
    let mut doc = s.document().unwrap().clone();
    let above = chain[1..].iter().chain([&sub_process]);
    for (id, holder) in chain.iter().zip(above) {
        tie(&mut doc, *id, &[(4, &[*holder])]);
    }
    let graph = read(&doc);
    // The sub-process is 70 steps above the first task, and 64 above the seventh.
    let scopes: Vec<bool> = chain.iter().map(|id| element(&graph, *id).scope.is_some()).collect();
    assert_eq!(scopes.iter().position(|is_held| *is_held), Some(6));
    assert!(scopes[6..].iter().all(|is_held| *is_held));
}

#[test]
fn a_member_of_a_group_stands_where_its_group_does() {
    let mut s = session();
    let sub_process = drop_at(&mut s, "expanded-sub-process", 5.0, 5.0);
    let tasks = [drop_at(&mut s, "task", 4.0, 5.0), drop_at(&mut s, "task", 6.0, 5.0)];
    let group = id_at(&run(&mut s, "shape.group", json!({"ids": tasks})), "id");
    put_in(&mut s, group, sub_process);
    let graph = graph_of(&s);
    for id in tasks {
        assert_eq!((place(&graph, id), element(&graph, id).is_member), ([None, None, Some(sub_process), None], true), "{id}");
    }
    assert!(!element(&graph, sub_process).is_member);
}

#[test]
fn the_members_of_an_elements_figure_are_no_elements() {
    let mut s = session();
    let event = drop_at(&mut s, "end-event", 2.0, 2.0);
    set_data(&mut s, event, "BpmnTriggerOrResult", Trigger::Terminate.word());
    let graph = graph_of(&s);
    assert_eq!((graph.elements.len(), place(&graph, event)), (1, [None; 4]));
}
