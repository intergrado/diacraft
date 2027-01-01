//! BPMN shapes inside a master of one's own are read as the shapes they stand for, and built-in shapes are read as they were.

use diacraft_doc::{CellAddr, Connects, ShapeRef};
use serde_json::{Value, json};

use super::*;
use crate::Session;
use crate::draw::page_mut;
use crate::solutions::process::graph::tests::{at, connect, drop_at, element, graph_of, id_at, join, put, put_connect, run, session, set_data, text};
use crate::solutions::process::graph::{Lane, Pool, Reached};

/// Two tasks named `Ask` and `Pay` with a sequence flow between them, at (2, 5) and (5, 5). → the `ID`s of the tasks and of the flow.
fn ask_and_pay(s: &mut Session) -> [u32; 3] {
    let (ask, pay) = (drop_at(s, "task", 2.0, 5.0), drop_at(s, "task", 5.0, 5.0));
    for (id, name) in [(ask, "Ask"), (pay, "Pay")] {
        run(s, "shape.set_text", json!({"id": id, "text": name}));
    }
    [ask, pay, join(s, "sequence-flow", ask, pay)]
}

/// Makes the shapes of the page `shapes` one master of one's own, deletes them, and gives the master's `ID`.
fn made_master(s: &mut Session, shapes: &[u32]) -> u32 {
    let made = run(s, "master.from_shapes", json!({"page": 1, "shapes": shapes, "name": "Ask and pay"}));
    run(s, "shape.delete", json!({"ids": shapes}));
    id_at(&made, "id")
}

/// The master of [`ask_and_pay`].
fn own_master(s: &mut Session) -> u32 {
    let shapes = ask_and_pay(s);
    made_master(s, &shapes)
}

/// Drops the master `master` of the drawing at (`x`, `y`). → the `ID` of the instance.
fn drop_own(s: &mut Session, master: u32, x: f64, y: f64) -> u32 {
    id_at(&run(s, "shape.drop", json!({"master": master, "stencil": "document", "page": 1, "x": x, "y": y})), "id")
}

fn names(graph: &ProcessGraph) -> Vec<&str> {
    graph.elements.iter().map(|element| element.name.as_str()).collect()
}

/// For each flow the names of the elements its ends are at, `-` for a loose end.
fn flows(graph: &ProcessGraph) -> Vec<(&str, &str)> {
    let name = |end: Option<Reached>| end.and_then(|end| graph.elements.get(end.element?)).map_or("-", |element| element.name.as_str());
    graph.flows.iter().map(|flow| (name(flow.from), name(flow.to))).collect()
}

/// The `ID`s of the shapes that are inside the shape `id` of the page, at any depth.
fn inside(s: &Session, id: u32) -> Vec<u32> {
    let doc = s.document().unwrap();
    let at: ShapeRef = doc.find_shape(Owner::Page(1), id).unwrap();
    let mut stack = vec![at];
    let mut ids = Vec::new();
    while let Some(at) = stack.pop() {
        for (place, member) in doc.shape(&at).unwrap().children.iter().enumerate() {
            ids.push(member.id);
            stack.push(at.child(u32::try_from(place).unwrap()));
        }
    }
    ids
}

#[test]
fn a_master_of_two_tasks_and_a_flow_drops_as_two_elements_and_a_flow_between_them() {
    let mut s = session();
    let master = own_master(&mut s);
    let instance = drop_own(&mut s, master, 5.0, 5.0);
    let graph = graph_of(&s);
    assert_eq!(names(&graph), ["Ask", "Pay"], "the strokes of the figures are no elements");
    assert_eq!(flows(&graph), [("Ask", "Pay")]);
    assert_eq!(graph.plain_lines, 0);
    assert!(graph.elements.iter().all(|element| element.is_member && inside(&s, instance).contains(&element.shape)), "{:?}", graph.elements);
}

#[test]
fn two_instances_give_four_elements_and_two_flows_with_no_mixing_and_each_row_of_the_master_is_read_once_for_each() {
    let mut s = session();
    let master = own_master(&mut s);
    let instances = [drop_own(&mut s, master, 5.0, 8.0), drop_own(&mut s, master, 5.0, 3.0)];
    crate::tally::draw::reset();
    let graph = graph_of(&s);
    assert_eq!(crate::tally::draw::connect_rows_read(), 4, "two rows of the master for each instance, and no row of the page");
    assert_eq!(names(&graph), ["Ask", "Pay", "Ask", "Pay"]);
    assert_eq!(flows(&graph), [("Ask", "Pay"), ("Ask", "Pay")]);
    for (flow, instance) in graph.flows.iter().zip(instances) {
        let own = inside(&s, instance);
        let ends = [flow.from, flow.to].map(|end| graph.elements[end.unwrap().element.unwrap()].shape);
        assert!(own.contains(&flow.shape) && ends.iter().all(|end| own.contains(end)), "{flow:?} in {own:?}");
    }
}

#[test]
fn instances_of_a_master_of_plain_shapes_between_those_of_one_with_tasks_change_nothing_of_what_the_latter_give() {
    let mut s = session();
    let boxes = [2.0, 5.0].map(|x| id_at(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 2.0})), "id"));
    let plain = id_at(&run(&mut s, "master.from_shapes", json!({"page": 1, "shapes": boxes, "name": "Boxes"})), "id");
    run(&mut s, "shape.delete", json!({"ids": boxes}));
    let master = own_master(&mut s);
    for (made, y) in [(plain, 9.0), (master, 7.0), (plain, 5.0), (master, 3.0)] {
        drop_own(&mut s, made, 5.0, y);
    }
    let graph = graph_of(&s);
    assert_eq!(names(&graph), ["Ask", "Pay", "Ask", "Pay"]);
    assert_eq!(flows(&graph), [("Ask", "Pay"), ("Ask", "Pay")]);
}

#[test]
fn a_copy_of_such_a_shape_is_read_as_it_is() {
    let mut s = session();
    let master = own_master(&mut s);
    let instance = drop_own(&mut s, master, 5.0, 8.0);
    run(&mut s, "shape.duplicate", json!({"ids": [instance]}));
    let graph = graph_of(&s);
    assert_eq!(names(&graph), ["Ask", "Pay", "Ask", "Pay"]);
    assert_eq!(flows(&graph), [("Ask", "Pay"), ("Ask", "Pay")]);
    assert_ne!(graph.flows[0].from, graph.flows[1].from);
}

#[test]
fn a_group_in_the_master_with_the_tasks_inside_it_gives_them_and_their_flow() {
    let mut s = session();
    let [ask, pay, flow] = ask_and_pay(&mut s);
    let group = id_at(&run(&mut s, "shape.group", json!({"ids": [ask, pay]})), "id");
    let master = made_master(&mut s, &[group, flow]);
    drop_own(&mut s, master, 5.0, 5.0);
    let graph = graph_of(&s);
    assert_eq!(names(&graph), ["Ask", "Pay"]);
    assert_eq!(flows(&graph), [("Ask", "Pay")]);
}

#[test]
fn a_member_whose_name_is_written_on_the_page_gives_that_name() {
    let mut s = session();
    let master = own_master(&mut s);
    drop_own(&mut s, master, 5.0, 5.0);
    let ask = graph_of(&s).elements[0].shape;
    run(&mut s, "shape.set_text", json!({"id": ask, "text": "Check"}));
    let graph = graph_of(&s);
    assert_eq!(names(&graph), ["Check", "Pay"]);
    assert_eq!(flows(&graph), [("Check", "Pay")]);
}

#[test]
fn a_master_made_by_a_paste_into_the_shapes_pane_is_read_the_same() {
    let mut s = session();
    let shapes = ask_and_pay(&mut s);
    run(&mut s, "edit.copy", json!({"ids": shapes, "page": 1}));
    let master = id_at(&run(&mut s, "master.paste", json!({}))["added"][0], "id");
    run(&mut s, "shape.delete", json!({"ids": shapes}));
    drop_own(&mut s, master, 5.0, 5.0);
    let graph = graph_of(&s);
    assert_eq!(names(&graph), ["Ask", "Pay"]);
    assert_eq!(flows(&graph), [("Ask", "Pay")]);
}

/// The master holds its glue and a drop gives the lines plain numbers, so that an end that was dragged off its shape since is no end glued to it.
#[test]
fn an_end_that_was_moved_off_its_shape_on_the_page_is_loose() {
    let mut s = session();
    let master = own_master(&mut s);
    drop_own(&mut s, master, 5.0, 5.0);
    let flow = graph_of(&s).flows[0].shape;
    let mut doc = s.document().unwrap().clone();
    put(&mut doc, flow, &CellAddr::direct("EndX"), text("50"));
    assert_eq!(flows(&ProcessGraph::read(&doc, 1).unwrap()), [("Ask", "-")]);
}

#[test]
fn a_row_of_the_page_for_an_end_counts_before_the_master() {
    let mut s = session();
    let master = own_master(&mut s);
    drop_own(&mut s, master, 5.0, 5.0);
    let other = drop_at(&mut s, "task", 12.0, 5.0);
    run(&mut s, "shape.set_text", json!({"id": other, "text": "Other"}));
    let flow = graph_of(&s).flows[0].shape;
    let mut doc = s.document().unwrap().clone();
    put_connect(&mut doc, connect(flow, "EndX", other, "PinX"), false);
    assert_eq!(flows(&ProcessGraph::read(&doc, 1).unwrap()), [("Ask", "Other")]);
}

/// The box of a shape that is turned or flipped is not upright on the page: an end is on it by the shape's own frame.
#[test]
fn an_instance_that_is_turned_or_flipped_keeps_both_ends_of_its_flow() {
    let mut s = session();
    let master = own_master(&mut s);
    let turned = drop_own(&mut s, master, 4.0, 8.0);
    let flipped = drop_own(&mut s, master, 4.0, 3.0);
    run(&mut s, "shape.rotate", json!({"ids": [turned], "angle": 90}));
    run(&mut s, "shape.flip", json!({"ids": [flipped], "axis": "horizontal"}));
    let graph = graph_of(&s);
    assert_eq!(flows(&graph), [("Ask", "Pay"), ("Ask", "Pay")]);
    let mut doc = s.document().unwrap().clone();
    put(&mut doc, graph.flows[0].shape, &CellAddr::direct("EndX"), text("50"));
    assert_eq!(flows(&ProcessGraph::read(&doc, 1).unwrap()), [("Ask", "-"), ("Ask", "Pay")]);
}

/// The slack is a length on paper: on a page of the scale 1:50 an end 0.005 in of paper off its shape is on it, and one 0.02 in off is not.
#[test]
fn the_slack_of_an_end_is_a_length_on_paper_on_a_page_with_a_drawing_scale() {
    let mut s = session();
    let master = own_master(&mut s);
    run(&mut s, "page.scale", json!({"paper": 1, "drawing": 50}));
    drop_own(&mut s, master, 5.0, 5.0);
    let graph = graph_of(&s);
    assert_eq!(flows(&graph), [("Ask", "Pay")]);
    let flow = graph.flows[0].shape;
    let doc = s.document().unwrap();
    let end = Reader::new(doc).number(&SheetRef::Shape(doc.find_shape(Owner::Page(1), flow).unwrap()), "EndX");
    // The end is on the left side of `Pay`, so that a smaller value takes it off the shape: 50 units of the drawing are one inch of paper.
    for (off, wanted) in [(0.25, ("Ask", "Pay")), (1.0, ("Ask", "-"))] {
        let mut doc = doc.clone();
        put(&mut doc, flow, &CellAddr::direct("EndX"), text(&format!("{}", end - off)));
        assert_eq!(flows(&ProcessGraph::read(&doc, 1).unwrap()), [wanted], "{off} off");
    }
}

/// The first 200,000 `Connect` rows count, those of a master too.
#[test]
fn the_rows_of_a_master_count_among_the_rows_that_are_read() {
    let mut s = session();
    let master = own_master(&mut s);
    drop_own(&mut s, master, 5.0, 5.0);
    let mut doc = s.document().unwrap().clone();
    let others = (0..200_000).map(|row| connect(100_000 + row, "BeginX", 1, "PinX"));
    page_mut(&mut doc, 1).unwrap().connects = Connects::from_vec(others.collect());
    crate::tally::draw::reset();
    let graph = ProcessGraph::read(&doc, 1).unwrap();
    assert_eq!(crate::tally::draw::connect_rows_read(), 200_000);
    assert_eq!(flows(&graph), [("-", "-")]);
}

// ------------------------------------------------------------------------------------------------------------------------- built-in shapes are read as they were

/// Writes the graph of a page, its whole answer, for a comparison of two runs.
fn print(page: &str, graph: &ProcessGraph) {
    let mut glued: Vec<(usize, usize)> = (0..graph.elements.len()).filter_map(|element| Some((element, graph.glued_to(element)?))).collect();
    glued.sort_unstable();
    let leaving: Vec<&[usize]> = (0..graph.elements.len()).map(|element| graph.outgoing(element)).collect();
    let ProcessGraph { elements, flows, pools, lanes, plain_lines, .. } = graph;
    let parts: (&[Element], &[Connector], &[Pool], &[Lane]) = (elements, flows, pools, lanes);
    println!("PAGE {page}: {parts:?} plain={plain_lines} glued={glued:?} leaving={leaving:?}");
}

/// The `ID`s of the pool, the lane and the scope of the element `id`.
fn held(graph: &ProcessGraph, id: u32) -> [Option<u32>; 3] {
    let of = element(graph, id);
    let shape = |place: Option<usize>| place.map(|place| graph.elements[place].shape);
    [of.pool.map(|pool| graph.pools[pool].shape), of.lane.map(|lane| graph.lanes[lane].shape), shape(of.scope)]
}

#[test]
fn a_page_of_plain_bpmn_shapes_is_read_as_it_was() {
    let mut s = session();
    let (start, task, gateway, end) = (
        drop_at(&mut s, "start-event", 1.0, 5.0),
        drop_at(&mut s, "task", 3.0, 5.0),
        drop_at(&mut s, "gateway", 5.0, 5.0),
        drop_at(&mut s, "end-event", 7.0, 5.0),
    );
    for (from, to) in [(start, task), (task, gateway), (gateway, end)] {
        join(&mut s, "sequence-flow", from, to);
    }
    set_data(&mut s, task, "BpmnName", "Enter");
    let graph = graph_of(&s);
    print("plain", &graph);
    assert_eq!(graph.elements.iter().map(|element| element.shape).collect::<Vec<_>>(), [start, task, gateway, end]);
    assert_eq!([start, task, gateway, end].map(|id| graph.outgoing(at(&graph, id)).len()), [1, 1, 1, 0]);
    assert!(graph.elements.iter().all(|element| !element.is_member));
}

#[test]
fn a_page_of_pools_with_lanes_is_read_as_it_was() {
    let mut s = session();
    let pool = drop_at(&mut s, "pool", 5.0, 5.0);
    let lanes = |s: &mut Session| -> Vec<u32> {
        let told: Value = run(s, "swimlane.info", json!({"page": 1}));
        told["structures"][0]["lanes"].as_array().unwrap().iter().map(|lane| id_at(lane, "id")).collect()
    };
    let first = lanes(&mut s)[0];
    run(&mut s, "swimlane.insert", json!({"lane": first, "where": "after"}));
    let [clerk, boss] = lanes(&mut s)[..] else { panic!("two lanes") };
    let (enter, approve) = (drop_at(&mut s, "task", 5.0, 5.0), drop_at(&mut s, "task", 7.0, 5.0));
    for (task, lane) in [(enter, clerk), (approve, boss)] {
        run(&mut s, "container.add_member", json!({"ids": [task], "container": lane}));
    }
    join(&mut s, "sequence-flow", enter, approve);
    let graph = graph_of(&s);
    print("pools", &graph);
    assert_eq!(held(&graph, enter), [Some(pool), Some(clerk), None]);
    assert_eq!(held(&graph, approve), [Some(pool), Some(boss), None]);
    assert_eq!((graph.pools.len(), graph.lanes.len(), graph.flows.len()), (1, 2, 1));
}

#[test]
fn a_page_of_a_sub_process_with_members_is_read_as_it_was() {
    let mut s = session();
    let sub_process = drop_at(&mut s, "expanded-sub-process", 5.0, 5.0);
    let (start, task) = (drop_at(&mut s, "start-event", 4.0, 5.0), drop_at(&mut s, "task", 6.0, 5.0));
    for id in [start, task] {
        run(&mut s, "container.add_member", json!({"ids": [id], "container": sub_process}));
    }
    join(&mut s, "sequence-flow", start, task);
    let graph = graph_of(&s);
    print("sub-process", &graph);
    assert_eq!(held(&graph, start), [None, None, Some(sub_process)]);
    assert_eq!(held(&graph, task), [None, None, Some(sub_process)]);
    assert_eq!(graph.flows.len(), 1);
}

#[test]
fn a_page_of_a_grouped_process_is_read_as_it_was() {
    let mut s = session();
    let shapes = ask_and_pay(&mut s);
    run(&mut s, "shape.group", json!({"ids": shapes}));
    let graph = graph_of(&s);
    print("grouped", &graph);
    assert_eq!(names(&graph), ["Ask", "Pay"]);
    assert_eq!(flows(&graph), [("Ask", "Pay")]);
    assert!(graph.elements.iter().all(|element| element.is_member));
}
