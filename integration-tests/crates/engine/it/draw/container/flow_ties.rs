//! The containers of a connector: glued to two shapes it is a member of every container that holds both, by any command
//! that glues it and whatever moves its shapes; with a loose end it goes by where it lies. What follows from it: Select Contents, copy, move, delete and the fit of a container, and the files.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Value};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::container::container::{add_container, assert_box, boxed, near, order, ties};
use crate::draw::container::lanes::lane_ties::{Lanes, assert_undone, in_containers, middle};
use crate::draw::container::lanes::swimlane::{codes, ids};
use crate::draw::container::lanes::swimlane_cells::opened;
use crate::draw::protect::protect::{Chart, a_chart, copies, drop_in, goes, lock_delete, stays_whole};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// The text of the cell of a connector that left every container it was in.
const EMPTIED: &str = "SUM(DEPENDSON(4))";

/// Adds a connector glued to the whole of `from` and of `to`.
fn connect(s: &mut Session, from: u32, to: u32) -> u32 {
    id_of(&run(s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}})))
}

/// Glues the end `end` of the connector to the whole of `target`, also where BPMN forbids the flow: a file may hold such a flow.
fn glue(s: &mut Session, id: u32, end: &str, target: u32) {
    run(s, "connector.reconnect", json!({"id": id, "end": end, "target": {"id": target}, "bpmn_check": false}));
}

/// A Task dropped in the lane `lane`, `dx` inches beside the middle of its first phase.
fn task(c: &mut Lanes, lane: usize, dx: f64) -> u32 {
    let (x, y) = c.crossing(lane, 0);
    drop_shape(&mut c.s, "bpmn.task", x + dx, y)
}

/// Moves the shape beside the middle of the first phase of the lane `lane`.
fn go(c: &mut Lanes, id: u32, lane: usize, dx: f64) {
    let (x, y) = c.crossing(lane, 0);
    c.go_to(id, (x + dx, y));
}

/// The cell of the connector is `text`, and no part of the structure names it.
#[track_caller]
fn assert_in_none(c: &Lanes, what: &str, id: u32, text: &str) {
    assert_eq!(ties(doc(&c.s), id), text, "{what}: connector {id}");
    for part in c.parts() {
        assert!(!holds(&c.s, part, id), "{what}: part {part} names connector {id}");
    }
}

/// Whether the container names the shape as its member.
fn holds(s: &Session, container: u32, id: u32) -> bool {
    codes(doc(s), container).get(&1).is_some_and(|members| members.contains(&id))
}

/// A sub-process on the page, 6 by 4 inches, with the Tasks A and B in it. → (session, sub-process, A, B)
fn process_of_two() -> (Session, u32, u32, u32) {
    let mut s = blank_session();
    let x = drop_shape(&mut s, "bpmn.expanded-sub-process", 5.0, 6.0);
    let b = boxed(doc(&s), x);
    run(&mut s, "shape.resize", json!({"id": x, "x": b.0, "y": b.1, "width": 6.0, "height": 4.0}));
    let (mx, my) = middle(&s, x);
    let (a, b) = (drop_shape(&mut s, "bpmn.task", mx - 1.5, my), drop_shape(&mut s, "bpmn.task", mx + 1.5, my));
    for id in [a, b] {
        assert_eq!(ties(doc(&s), id), in_containers(&[x]), "the fixture: a Task in the sub-process");
    }
    (s, x, a, b)
}

/// Two rectangles with a plain container round them, and a third outside it. → (session, the rectangles, the container)
fn three_and_a_container() -> (Session, [u32; 3], u32) {
    let mut s = blank_session();
    let shapes = [3.0, 6.0, 12.0].map(|x| drop_shape(&mut s, "rectangle", x, 6.0));
    let k = add_container(&mut s, json!({"ids": [shapes[0], shapes[1]]}));
    (s, shapes, k)
}

// ---- what holds both ---------------------------------------------------------------------------------------------------------------------------------------------

/// The flows of a pool, their ties after each glue, and what they are when a Task is dragged away.
#[test]
fn v40_a_flow_of_a_pool_belongs_to_what_holds_both_its_tasks() {
    for begin_first in [true, false] {
        let mut c = Lanes::pool(2, 1);
        let (first, second, fifth) = (task(&mut c, 0, -2.0), task(&mut c, 0, 2.0), task(&mut c, 1, 2.0));
        let flow = drop_shape(&mut c.s, "bpmn.sequence-flow", 30.0, -3.0);
        assert_in_none(&c, "let go on the page", flow, "");
        let ends = [("begin", first), ("end", second)];
        let (one, other) = if begin_first { (ends[0], ends[1]) } else { (ends[1], ends[0]) };
        glue(&mut c.s, flow, one.0, one.1);
        assert_in_none(&c, "after the first glue", flow, "");
        glue(&mut c.s, flow, other.0, other.1);
        let (lanes, list, phase) = (c.lanes.clone(), c.list, c.phases[0]);
        c.assert_names("both in the first lane", flow, &[lanes[0], list, phase]);
        let across = connect(&mut c.s, second, fifth);
        c.assert_names("from lane to lane", across, &[list, phase]);
        let message = drop_shape(&mut c.s, "bpmn.message-flow", 30.0, -3.0);
        glue(&mut c.s, message, "begin", first);
        glue(&mut c.s, message, "end", fifth);
        c.assert_names("a Message Flow from lane to lane", message, &[list, phase]);

        let was = snapshot(&c.s);
        go(&mut c, second, 1, -2.0);
        c.assert_names("its Task dragged into the other lane", flow, &[list, phase]);
        c.assert_names("its Task dragged into its other Task's lane", across, &[lanes[1], list, phase]);
        assert_undone(&mut c.s, &was);
        c.assert_names("undone", flow, &[lanes[0], list, phase]);
        c.go_to(second, (30.0, -6.0));
        assert_in_none(&c, "its Task dragged out of the pool", flow, EMPTIED);
        assert_in_none(&c, "its Task dragged out of the pool", across, EMPTIED);
        c.assert_names("a flow of the Tasks that stayed", message, &[list, phase]);
        assert_undone(&mut c.s, &was);
        go(&mut c, second, 0, 1.8);
        c.assert_names("moved within the lane", flow, &[lanes[0], list, phase]);
        check_session(&c.s).unwrap();
    }
}

/// With both ends free it goes by where it lies, as any shape.
#[test]
fn v40_a_flow_let_go_in_a_lane_is_in_the_parts_it_lies_in() {
    let mut c = Lanes::pool(2, 1);
    let (at, holders) = (c.crossing(0, 0), [c.lanes[0], c.list, c.phases[0]]);
    let flow = drop_shape(&mut c.s, "bpmn.sequence-flow", at.0, at.1);
    c.assert_names("let go in the lane", flow, &holders);
    c.go_to(flow, (30.0, -6.0));
    assert_in_none(&c, "dragged by its middle out of the pool", flow, EMPTIED);
    c.go_to(flow, at);
    c.assert_names("dragged back", flow, &holders);
    check_session(&c.s).unwrap();
}

/// From pool to pool.
#[test]
fn v40_a_flow_between_two_pools_is_in_no_container() {
    let mut c = Lanes::pool(2, 1);
    let second = task(&mut c, 0, 2.0);
    let other = drop_shape(&mut c.s, "bpmn.pool", 40.0, 6.0);
    let (x, y) = middle(&c.s, other);
    let eighth = drop_shape(&mut c.s, "bpmn.task", x, y);
    // Its lane and the list of lanes: a pool that was just dropped has no phase.
    assert_eq!(codes(doc(&c.s), eighth).get(&4).map(Vec::len), Some(2), "the fixture: a Task in the other pool");
    let flow = connect(&mut c.s, second, eighth);
    assert_in_none(&c, "from pool to pool", flow, "");
    check_session(&c.s).unwrap();
}

/// The flows of a sub-process, its lock, Add to Underlying Container and its copy.
#[test]
fn v40_a_flow_of_a_sub_process_belongs_to_it_and_goes_with_its_copy() {
    let (mut s, x, a, b) = process_of_two();
    let outside = drop_shape(&mut s, "bpmn.task", 16.0, 6.0);
    let (within, leaving) = (connect(&mut s, a, b), connect(&mut s, b, outside));
    assert_eq!([within, leaving].map(|id| ties(doc(&s), id)), [in_containers(&[x]), String::new()]);
    assert_eq!([within, leaving].map(|id| holds(&s, x, id)), [true, false]);

    let was = snapshot(&s);
    run(&mut s, "container.add_member", json!({ "ids": [within] }));
    let now = snapshot(&s);
    assert!(now.document == was.document && now.undo_steps == was.undo_steps, "Add to Underlying Container changes no tie and makes no step");

    run(&mut s, "edit.copy", json!({ "ids": [x] }));
    assert_eq!(copies(&s), Some(4), "the sub-process, its Tasks and the flow between them");
    let copy: BTreeSet<u32> = ids(&run(&mut s, "edit.paste", json!({"x": 5.0, "y": -8.0}))["ids"]).into_iter().collect();
    let rows: Vec<(u32, u32)> =
        doc(&s).page(1).unwrap().connects.iter().filter(|c| copy.contains(&c.from_sheet)).map(|c| (c.from_sheet, c.to_sheet)).collect();
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(rows.iter().all(|(_, to)| copy.contains(to)), "glued between the copies: {rows:?}");
    let copied = codes(doc(&s), rows[0].0).get(&4).cloned().unwrap_or_default();
    assert!(copied.len() == 1 && copy.contains(&copied[0]) && holds(&s, copied[0], rows[0].0), "in the copy of the sub-process: {copied:?}");

    run(&mut s, "container.lock", json!({"ids": [x], "locked": true}));
    let back = connect(&mut s, b, a);
    assert_eq!((ties(doc(&s), back), holds(&s, x, back)), (String::new(), false), "a locked container takes none");
    assert_eq!((ties(doc(&s), within), holds(&s, x, within)), (in_containers(&[x]), true), "and loses none");
    check_session(&s).unwrap();
}

/// V41.
#[test]
fn v41_a_plain_container_takes_a_connector_as_the_parts_of_a_pool_do() {
    let (mut s, [r1, r2, r3], k) = three_and_a_container();
    let (within, leaving) = (connect(&mut s, r1, r2), connect(&mut s, r1, r3));
    assert_eq!([within, leaving].map(|id| ties(doc(&s), id)), [in_containers(&[k]), String::new()]);
    assert_eq!(codes(doc(&s), k).get(&1), Some(&vec![r1, r2, within]));
    let free = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 4.2, "y": 6.3}, "to": {"x": 4.8, "y": 6.3}})));
    assert_eq!(ties(doc(&s), free), in_containers(&[k]), "let go in the container with both ends free");
    run(&mut s, "shape.move", json!({"ids": [free], "dx": 0.0, "dy": -5.0}));
    assert_eq!((ties(doc(&s), free), holds(&s, k, free)), (EMPTIED.to_owned(), false), "dragged by its middle out of it");
    run(&mut s, "container.lock", json!({"ids": [k], "locked": true}));
    let back = connect(&mut s, r2, r1);
    assert_eq!((ties(doc(&s), back), holds(&s, k, back)), (String::new(), false), "the container is locked");
    assert!(holds(&s, k, within));
    check_session(&s).unwrap();
}

/// V42, its middle bullets.
#[test]
fn v42_the_connectors_of_a_plain_flowchart_follow_their_shapes_from_lane_to_lane() {
    let mut c = Lanes::plain(2);
    let [near_phase, far_phase] = [0, 1].map(|phase| c.crossing(0, phase).0);
    let (upper, lower) = (c.crossing(0, 0).1, c.crossing(1, 0).1);
    let [p1, p2, p3, p4] = [(near_phase - 1.1, upper), (near_phase + 1.1, upper), (near_phase + 1.1, lower), (far_phase, upper)]
        .map(|(x, y)| drop_shape(&mut c.s, "process", x, y));
    let [one_two, one_three, two_four] = [(p1, p2), (p1, p3), (p2, p4)].map(|(from, to)| connect(&mut c.s, from, to));
    let (lanes, list, phase) = (c.lanes.clone(), c.list, c.phases[0]);
    c.assert_names("within a lane and a phase", one_two, &[lanes[0], list, phase]);
    c.assert_names("across the lanes", one_three, &[list, phase]);
    c.assert_names("across the phases", two_four, &[lanes[0], list]);
    c.go_to(p1, (near_phase - 1.1, lower));
    c.assert_names("its first shape dragged into the second lane", one_two, &[list, phase]);
    c.assert_names("both in the second lane now", one_three, &[lanes[1], list, phase]);
    c.assert_names("not of the shape that moved", two_four, &[lanes[0], list]);
    check_session(&c.s).unwrap();
}

/// V44, its flow, and a flow deeper than it: between two Tasks of the sub-process, which the lane holds.
#[test]
fn v44_a_flow_to_a_sub_process_in_a_lane_has_the_ties_of_the_lane_and_one_in_it_names_it_too() {
    let mut c = Lanes::pool(1, 1);
    c.run("swimlane.resize", json!({"id": c.lanes[0], "size": 5.75}));
    c.run("swimlane.resize", json!({"id": c.lanes[0], "length": 10.6}));
    let process = drop_shape(&mut c.s, "bpmn.expanded-sub-process", 20.0, 6.0);
    let b = boxed(doc(&c.s), process);
    c.run("shape.resize", json!({"id": process, "x": b.0, "y": b.1, "width": 6.0, "height": 4.0}));
    go(&mut c, process, 0, 1.5);
    let of_lane = [c.lanes[0], c.list, c.phases[0]];
    c.assert_names("the sub-process", process, &of_lane);
    let before = task(&mut c, 0, -3.7);
    let flow = id_of(&c.run("connector.add", json!({"from": {"id": before}, "to": {"id": process, "point": 1}})));
    c.assert_names("from a Task of the lane to the sub-process", flow, &of_lane);
    let (first, second) = (task(&mut c, 0, 0.0), task(&mut c, 0, 3.0));
    let inner = connect(&mut c.s, first, second);
    c.assert_names("between two Tasks of the sub-process", inner, &[process, of_lane[0], of_lane[1], of_lane[2]]);
    assert!(holds(&c.s, process, inner));
    let out = connect(&mut c.s, before, first);
    c.assert_names("from the lane into the sub-process", out, &of_lane);
    // The sub-process dragged out of the pool takes along what lies in it, and the flows into it leave the lane.
    c.go_to(process, (30.0, -10.0));
    c.assert_names("out of the pool with the sub-process", inner, &[process]);
    assert_in_none(&c, "its sub-process left the pool", flow, EMPTIED);
    assert_in_none(&c, "the Task at its end left the pool", out, EMPTIED);
    check_session(&c.s).unwrap();
}

/// Every command that glues gives the same ties.
#[test]
fn each_way_to_glue_two_tasks_of_a_lane_gives_the_same_ties() {
    let mut c = Lanes::pool(2, 1);
    let (first, second) = (task(&mut c, 0, -2.0), task(&mut c, 0, 2.0));
    let (lanes, list, phase) = (c.lanes.clone(), c.list, c.phases[0]);
    let added = connect(&mut c.s, first, second);
    c.assert_names("connector.add", added, &[lanes[0], list, phase]);
    let free = id_of(&c.run("connector.add", json!({"from": {"x": 30.0, "y": -3.0}, "to": {"x": 32.0, "y": -3.0}})));
    glue(&mut c.s, free, "end", first);
    glue(&mut c.s, free, "begin", second);
    c.assert_names("connector.reconnect", free, &[lanes[0], list, phase]);
    // Let go again: with one end loose it keeps its ties, and with both it goes by where it lies.
    c.run("connector.reconnect", json!({"id": free, "end": "end", "target": {"x": 30.0, "y": -3.0}}));
    c.assert_names("one end let go", free, &[lanes[0], list, phase]);
    c.run("connector.reconnect", json!({"id": free, "end": "begin", "target": {"x": 32.0, "y": -3.0}}));
    assert_in_none(&c, "both ends let go outside", free, EMPTIED);

    c.run("edit.copy", json!({ "ids": [first, second, added] }));
    let (x, y) = c.crossing(1, 0);
    let pasted: BTreeSet<u32> = ids(&c.run("edit.paste", json!({"x": x, "y": y}))["ids"]).into_iter().collect();
    let copy = doc(&c.s).page(1).unwrap().connects.iter().map(|row| row.from_sheet).find(|from| pasted.contains(from)).unwrap();
    c.assert_names("a paste of all three", copy, &[lanes[1], list, phase]);

    let mut c = Lanes::pool(2, 1);
    let first = task(&mut c, 0, -2.0);
    let made = c.run("connector.autoconnect", json!({"from": first, "direction": "right"}));
    let made = u32::try_from(made["connector"].as_u64().unwrap()).unwrap();
    c.assert_names("AutoConnect", made, &[c.lanes[0], c.list, c.phases[0]]);
    check_session(&c.s).unwrap();
}

/// Beside a shape of a lane the new shape is in line with it, whatever the two are, and has the ties of a shape let go there. A second one is slid beside the first.
#[test]
fn a_shape_that_an_arrow_makes_in_a_lane_is_in_the_lane_as_one_let_go_there() {
    let id = |answer: &Json, name: &str| u32::try_from(answer[name].as_u64().unwrap()).unwrap();
    for master in [None, Some("decision")] {
        let mut c = Lanes::plain(1);
        let (x, y) = c.crossing(0, 0);
        let first = drop_shape(&mut c.s, "process", x - 2.0, y);
        let holders = [c.lanes[0], c.list, c.phases[0]];
        let mut asked = json!({"from": first, "direction": "right"});
        if let Some(master) = master {
            asked["master"] = json!(master);
        }
        let told = c.run("connector.autoconnect", asked.clone());
        let (made, line) = (id(&told, "id"), id(&told, "connector"));
        let at = middle(&c.s, made);
        assert!(near(at.1, y) && at.0 > x - 2.0, "{master:?}: in line with the first: {at:?}");
        assert!(near(told["x"].as_f64().unwrap(), at.0) && near(told["y"].as_f64().unwrap(), at.1), "{master:?}: {told}");
        c.assert_names("the shape", made, &holders);
        c.assert_names("its connector", line, &holders);
        let told = c.run("connector.autoconnect", asked);
        assert!(!near(middle(&c.s, id(&told, "id")).1, y), "{master:?}: the place is taken now: {told}");
        check_session(&c.s).unwrap();
    }
}

/// A container that the shape is not in holds its place as any shape does.
#[test]
fn a_container_beside_the_shape_is_in_the_way_of_an_arrow() {
    let mut s = blank_session();
    let from = drop_shape(&mut s, "rectangle", 3.0, 6.0);
    let k = add_container(&mut s, json!({"x": 6.0, "y": 6.0, "width": 2.0, "height": 2.0}));
    let around = boxed(doc(&s), k);
    let told = run(&mut s, "connector.autoconnect", json!({"from": from, "direction": "right"}));
    let made = u32::try_from(told["id"].as_u64().unwrap()).unwrap();
    let b = boxed(doc(&s), made);
    assert!(b.1 >= around.3 || b.3 <= around.1, "slid past the container: {b:?} and {around:?}");
    assert_eq!((ties(doc(&s), made).as_str(), order(doc(&s)).len()), ("", 4), "in no container");
    check_session(&s).unwrap();
}

/// A container put round the shapes of a connector, and taken away, whichever came first.
#[test]
fn a_connector_older_than_the_container_round_its_shapes_joins_it_and_leaves_it_with_them() {
    let mut s = blank_session();
    let shapes = [3.0, 6.0].map(|x| drop_shape(&mut s, "rectangle", x, 6.0));
    let flow = connect(&mut s, shapes[0], shapes[1]);
    let inner = add_container(&mut s, json!({ "ids": shapes }));
    assert_eq!((ties(doc(&s), flow), holds(&s, inner, flow)), (in_containers(&[inner]), true));
    let outer = add_container(&mut s, json!({ "ids": [inner] }));
    assert_eq!(codes(doc(&s), flow).get(&4), Some(&vec![inner, outer]), "at any depth");
    run(&mut s, "container.disband", json!({ "ids": [inner] }));
    assert_eq!(ties(doc(&s), flow), in_containers(&[outer]));
    // A group of one of its shapes stands in that shape's place.
    let more = drop_shape(&mut s, "rectangle", 6.2, 6.0);
    run(&mut s, "shape.group", json!({ "ids": [shapes[1], more] }));
    assert_eq!(ties(doc(&s), flow), in_containers(&[outer]), "an end on a shape of a group is on the group");
    run(&mut s, "container.disband", json!({ "ids": [outer] }));
    assert_eq!(codes(doc(&s), flow).get(&4).cloned().unwrap_or_default(), Vec::<u32>::new());
    check_session(&s).unwrap();
}

/// An end on another connector is a loose end: the connector keeps the ties it has.
#[test]
fn a_connector_glued_to_a_connector_counts_that_end_as_loose() {
    let (mut s, [r1, r2, _], k) = three_and_a_container();
    let first = connect(&mut s, r1, r2);
    let place = json!({"id": first, "x": 4.5, "y": 6.0});
    let onto = id_of(&run(&mut s, "connector.add", json!({"from": {"id": r1}, "to": place})));
    assert_eq!((ties(doc(&s), onto), holds(&s, k, onto)), (String::new(), false), "from a shape onto a connector");
    let free = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 4.2, "y": 6.3}, "to": {"x": 4.8, "y": 6.3}})));
    run(&mut s, "connector.reconnect", json!({"id": free, "end": "end", "target": place}));
    assert_eq!((ties(doc(&s), free), holds(&s, k, free)), (in_containers(&[k]), true), "a member that is glued onto a connector");
    check_session(&s).unwrap();
}

// ---- the locks ---------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_locked_lane_takes_no_flow_and_keeps_the_one_it_has() {
    let mut c = Lanes::pool(2, 1);
    let (first, second) = (task(&mut c, 0, -2.0), task(&mut c, 0, 2.0));
    let held = connect(&mut c.s, first, second);
    let (lanes, list, phase) = (c.lanes.clone(), c.list, c.phases[0]);
    c.run("container.lock", json!({"ids": [lanes[0]], "locked": true}));
    let new = connect(&mut c.s, second, first);
    c.assert_names("glued in the locked lane", new, &[list, phase]);
    go(&mut c, second, 1, 2.0);
    c.assert_names("its Task dragged out of the locked lane, which keeps both", held, &[lanes[0], list, phase]);
    check_session(&c.s).unwrap();
}

/// The connectors of a container stand on a layer of their own, locked: the container is moved, and its connectors follow their shapes.
#[test]
fn a_connector_on_a_locked_layer_does_not_hold_its_container_back() {
    let (mut s, [r1, r2, _], k) = three_and_a_container();
    let flow = connect(&mut s, r1, r2);
    run(&mut s, "layer.add", json!({"name": "Wires"}));
    run(&mut s, "layer.assign", json!({"ids": [flow], "layers": ["Wires"]}));
    run(&mut s, "layer.set", json!({"layer": "Wires", "lock": true}));
    let was = num(doc(&s), flow, "BeginX");
    run(&mut s, "shape.move", json!({"ids": [k], "dx": 1.0, "dy": 0.0}));
    assert!(near(num(doc(&s), flow, "BeginX"), was + 1.0));
    assert!(holds(&s, k, flow));
}

/// The same for a flowchart that is laid out again, turned or mirrored.
#[test]
fn a_connector_on_a_locked_layer_does_not_hold_the_layout_of_its_flowchart_back() {
    for (command, params) in [
        ("swimlane.resize", json!({"size": 6.0})),
        ("swimlane.direction", json!({"direction": "right_to_left"})),
        ("swimlane.orientation", json!({"orientation": "vertical"})),
    ] {
        let mut c = Lanes::plain(2);
        let ends = [0, 1].map(|lane| {
            let (x, y) = c.crossing(lane, 1);
            drop_shape(&mut c.s, "rectangle", x, y)
        });
        let flow = connect(&mut c.s, ends[0], ends[1]);
        let holders = [c.list, c.phases[1]];
        c.assert_names("the fixture", flow, &holders);
        c.run("layer.add", json!({"name": "Wires"}));
        c.run("layer.assign", json!({"ids": [flow], "layers": ["Wires"]}));
        c.run("layer.set", json!({"layer": "Wires", "lock": true}));
        let was = middle(&c.s, ends[0]);
        let id = if command == "swimlane.resize" { c.phases[0] } else { c.lanes[0] };
        let mut params = params;
        params["id"] = json!(id);
        c.run(command, params);
        assert_ne!(middle(&c.s, ends[0]), was, "{command}: the fixture: the shapes moved");
        let b = boxed(doc(&c.s), ends[0]);
        let (x, y) = (num(doc(&c.s), flow, "BeginX"), num(doc(&c.s), flow, "BeginY"));
        assert!(b.0 - 1.0e-6 <= x && x <= b.2 + 1.0e-6 && b.1 - 1.0e-6 <= y && y <= b.3 + 1.0e-6, "{command}: its begin is on its shape");
        c.assert_names(command, flow, &holders);
    }
}

// ---- a delete and a cut with locked shapes: each names what goes, what stays and what is listed ------------------------------------------

/// A flowchart of two lanes and two phases with a rectangle in the first lane, two in the second, a connector from lane to lane and one within the second lane.
/// → (session, its parts, the rectangles, the connectors)
fn a_wired_chart() -> (Session, Chart, [u32; 3], [u32; 2]) {
    let (mut s, c) = a_chart(2);
    let shapes = [(0, 0.3), (1, 0.3), (1, 0.75)].map(|(lane, across)| drop_in(&mut s, c.lanes[lane], across));
    let flows = [(shapes[0], shapes[1]), (shapes[1], shapes[2])].map(|(from, to)| connect(&mut s, from, to));
    assert_eq!([holds(&s, c.l, flows[0]), holds(&s, c.lanes[1], flows[1])], [true, true], "the fixture: a connector of the list and one of the lane");
    (s, c, shapes, flows)
}

/// The shapes of `all` that are not among `stay`.
fn all_but(all: &[u32], stay: &[u32]) -> Vec<u32> {
    all.iter().copied().filter(|id| !stay.contains(id)).collect()
}

/// A locked lane stays with the connector within it, and the one to a shape of the lane that goes goes; with everything selected both go.
#[test]
fn a_locked_lane_keeps_the_connector_within_it_and_the_one_to_another_lane_goes() {
    let (mut s, c, [x, y, z], [across, within]) = a_wired_chart();
    let b = c.lanes[1];
    lock_delete(&mut s, &[b]);
    let all: Vec<u32> = c.all().into_iter().chain([x, y, z, across, within]).collect();
    let with_the_lane = [b, y, z, within];
    goes(&mut s, &[c.d], &all_but(&all, &with_the_lane), &with_the_lane, &[b]);
    goes(&mut s, &all, &all_but(&all, &[b]), &[b], &[b]);
    // The list alone stays with its locked lane, and the connector goes with the shape of the lane that goes.
    let gone = [c.lanes[0], x, across];
    goes(&mut s, &[c.l], &gone, &all_but(&all, &gone), &[c.l, b]);
}

/// A connector from lane to lane that is locked itself stays alone, and is listed once.
#[test]
fn a_locked_connector_from_lane_to_lane_stays_alone_and_the_flowchart_goes() {
    let (mut s, c, [x, y, z], [across, within]) = a_wired_chart();
    lock_delete(&mut s, &[across]);
    let all: Vec<u32> = c.all().into_iter().chain([x, y, z, across, within]).collect();
    for named in [&[c.d][..], &all[..]] {
        goes(&mut s, named, &all_but(&all, &[across]), &[across], &[across]);
    }
    let gone = [c.lanes[0], c.lanes[1], x, y, z, within];
    goes(&mut s, &[c.l], &gone, &all_but(&all, &gone), &[c.l, across]);
}

/// A list whose lanes are all locked stays whole with the connector between them, which is no item of it. With the frame it goes, as every free shape of what goes does.
#[test]
fn a_connector_between_two_locked_lanes_stays_with_the_list_and_goes_with_the_frame() {
    let (mut s, c, [x, y, z], [across, within]) = a_wired_chart();
    lock_delete(&mut s, &c.lanes);
    stays_whole(&mut s, c.l, c.lanes[0]);
    let all: Vec<u32> = c.all().into_iter().chain([x, y, z, across, within]).collect();
    let stay = [c.lanes[0], c.lanes[1], x, y, z, within];
    goes(&mut s, &[c.d], &all_but(&all, &stay), &stay, &c.lanes);
}

/// A container and a list that their own lock keeps give up a connector with a shape it is glued to, and keep it when both its shapes stay.
#[test]
fn what_its_own_lock_keeps_gives_up_a_connector_with_one_of_its_shapes() {
    let (mut s, [r1, r2, _], k) = three_and_a_container();
    let flow = connect(&mut s, r1, r2);
    lock_delete(&mut s, &[k, r1]);
    goes(&mut s, &[k], &[r2, flow], &[k, r1], &[k, r1]);
    lock_delete(&mut s, &[r2]);
    let refused = s.execute("shape.delete", &json!({ "ids": [k] })).unwrap_err().to_string();
    assert!(refused.contains("locked against deletion"), "nothing is left to delete: {refused}");
    assert!(holds(&s, k, flow));

    let (mut s, c, [x, y, z], [across, within]) = a_wired_chart();
    lock_delete(&mut s, &[c.l, c.lanes[1]]);
    let all: Vec<u32> = c.all().into_iter().chain([x, y, z, across, within]).collect();
    let gone = [c.lanes[0], x, across];
    goes(&mut s, &[c.l], &gone, &all_but(&all, &gone), &[c.l, c.lanes[1]]);
}

// ---- what follows from it ----------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_connector_of_a_container_is_selected_copied_moved_and_deleted_with_it() {
    let (mut s, [r1, r2, r3], k) = three_and_a_container();
    let flow = connect(&mut s, r1, r2);
    assert_eq!(run(&mut s, "container.select_contents", json!({ "ids": [k] }))["ids"], json!([r1, r2, flow]));
    run(&mut s, "edit.copy", json!({ "ids": [k] }));
    assert_eq!(copies(&s), Some(4));
    let ends = |s: &Session| ["BeginX", "BeginY", "EndX", "EndY"].map(|cell| num(doc(s), flow, cell));
    for named in [vec![k], vec![k, flow], vec![k, r1, flow]] {
        let was = ends(&s);
        run(&mut s, "shape.move", json!({"ids": named, "dx": 0.5, "dy": -0.25}));
        let now = ends(&s);
        for (at, by) in [0.5, -0.25, 0.5, -0.25].into_iter().enumerate() {
            assert!(near(now[at], was[at] + by), "{named:?}: once: from {was:?} to {now:?}");
        }
        assert_eq!(ties(doc(&s), flow), in_containers(&[k]));
    }
    let was = snapshot(&s);
    let answer = run(&mut s, "shape.delete", json!({ "ids": [k] }));
    assert_eq!((answer["deleted"].as_u64(), order(doc(&s))), (Some(4), vec![r3]), "{answer}");
    assert_undone(&mut s, &was);
}

/// Fit to Contents and Automatic Resize ask for the room of the shapes alone, however far a connector of the container reaches.
#[test]
fn a_container_is_not_sized_for_its_connectors() {
    for mode in ["none", "expand", "fit"] {
        let (mut s, [r1, r2, _], k) = three_and_a_container();
        run(&mut s, "container.auto_resize", json!({"ids": [k], "mode": mode}));
        run(&mut s, "container.fit", json!({ "ids": [k] }));
        let was = boxed(doc(&s), k);
        connect(&mut s, r1, r2);
        // Its middle is in the container and its end 2.5 inches outside.
        let free = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 3.0, "y": 6.3}, "to": {"x": 9.0, "y": 6.3}})));
        assert!(holds(&s, k, free), "{mode}: the fixture: a loose connector that reaches out");
        run(&mut s, "shape.move", json!({"ids": [r1], "dx": 0.0, "dy": 0.0625}));
        run(&mut s, "shape.move", json!({"ids": [r1], "dx": 0.0, "dy": -0.0625}));
        run(&mut s, "container.fit", json!({ "ids": [k] }));
        assert_box(mode, boxed(doc(&s), k), was);
    }
}

// ---- the files ---------------------------------------------------------------------------------------------------------------------------------------------------

/// Puts the text in the `Relationships` cell of the shape of the model.
fn put_ties(d: &mut Document, id: u32, text: &str) {
    let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
    let at = page.shapes.iter().position(|shape| shape.id == id).unwrap();
    let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
    let cell = Cell::with_formula(text, Some(Value::from_text("0")));
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Relationships"), cell);
}

/// The pool of two lanes with a flow in the first and one across, and the flows.
fn pool_with_flows() -> (Lanes, [u32; 2]) {
    let mut c = Lanes::pool(2, 1);
    let (first, second, fifth) = (task(&mut c, 0, -2.0), task(&mut c, 0, 2.0), task(&mut c, 1, 2.0));
    let flows = [(first, second), (second, fifth)].map(|(from, to)| {
        let flow = drop_shape(&mut c.s, "bpmn.sequence-flow", 30.0, -3.0);
        glue(&mut c.s, flow, "begin", from);
        glue(&mut c.s, flow, "end", to);
        flow
    });
    (c, flows)
}

/// The model `d` as a file holds it whose connectors `flows` are in no container.
pub(crate) fn untied(d: &Document, flows: &[u32]) -> Document {
    let mut out = d.clone();
    for id in order(d) {
        let mut text = ties(d, id);
        if flows.contains(&id) {
            text = EMPTIED.to_owned();
        }
        for flow in flows {
            text = text.replace(&format!(",Sheet.{flow}!SheetRef()"), "");
        }
        if !text.is_empty() {
            put_ties(&mut out, id, &text);
        }
    }
    out
}

/// The drawing of `s` as a file holds it whose connector `flow` is in no container. An edit of `s` would give it the containers of its two shapes.
pub(crate) fn reopened_in_none(s: &Session, flow: u32) -> (Session, Dir, String) {
    let back = opened(&untied(doc(s), &[flow]));
    assert_eq!(ties(doc(&back.0), flow), EMPTIED, "the fixture: the connector is no member");
    back
}

#[test]
fn the_ties_of_the_flows_come_back_from_each_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let (mut c, flows) = pool_with_flows();
        let was = flows.map(|flow| ties(doc(&c.s), flow));
        assert_eq!(was, [in_containers(&[c.lanes[0], c.list, c.phases[0]]), in_containers(&[c.list, c.phases[0]])], "the fixture");
        let dir = Dir::new();
        let path = dir.path(&format!("flows.{ext}"));
        c.run("file.save_as", json!({ "path": path }));
        for turn in 0..2 {
            let mut s = Session::isolated();
            run(&mut s, "file.open", json!({ "path": path }));
            let back = Lanes::read(s);
            back.assert_names(&format!("{ext}, {turn}"), flows[0], &[back.lanes[0], back.list, back.phases[0]]);
            back.assert_names(&format!("{ext}, {turn}"), flows[1], &[back.list, back.phases[0]]);
            c = back;
            c.run("file.save", json!({}));
        }
    }
}

/// A drawing of a file keeps its ties as they were read, until an edit touches a connector or one of its shapes.
#[test]
fn a_files_flows_keep_their_ties_until_an_edit_touches_them_or_their_shapes() {
    let (c, flows) = pool_with_flows();
    let (s, _dir, _path) = opened(&untied(doc(&c.s), &flows));
    let mut back = Lanes::read(s);
    let shapes: Vec<u32> =
        doc(&back.s).page(1).unwrap().connects.iter().filter(|row| flows.contains(&row.from_sheet)).map(|row| row.to_sheet).collect();
    let in_none = |c: &Lanes, what: &str| {
        for flow in flows {
            assert!(!c.parts().iter().any(|part| holds(&c.s, *part, flow)), "{what}: flow {flow}");
        }
    };
    in_none(&back, "as they are read");
    back.run("shape.set_text", json!({"id": shapes[0], "text": "Pay"}));
    let elsewhere = drop_shape(&mut back.s, "rectangle", 30.0, -3.0);
    back.run("shape.move", json!({"ids": [elsewhere], "dx": 1.0, "dy": 0.0}));
    in_none(&back, "edits of other things");
    // The first Task has one flow, the one within the lane.
    back.run("shape.move", json!({"ids": [shapes[0]], "dx": 0.25, "dy": 0.0}));
    back.assert_names("its Task moved", flows[0], &[back.lanes[0], back.list, back.phases[0]]);
    assert!(!holds(&back.s, back.list, flows[1]), "not a flow of a shape that moved");
}

/// The parent that each file gives a flow does not hang on the containers it names.
#[test]
fn the_exports_give_a_flow_the_parent_they_give_one_in_no_container() {
    let (c, flows) = pool_with_flows();
    let parents = |d: &Document| {
        let (mut s, dir, _path) = opened(d);
        let mut said: Vec<Json> = Vec::new();
        let bpmn = dir.path("flows.bpmn");
        run(&mut s, "file.export", json!({ "path": bpmn }));
        let text = std::fs::read_to_string(&bpmn).unwrap();
        // How many flows each process of the file holds, in the file's order.
        said.push(json!(text.split("<bpmn:process ").map(|part| part.matches("<bpmn:sequenceFlow ").count()).collect::<Vec<usize>>()));
        let drawio = dir.path("flows.drawio");
        run(&mut s, "file.export", json!({ "path": drawio }));
        let text = std::fs::read_to_string(&drawio).unwrap();
        for flow in flows {
            // The cell of a flow with data stands in an element that holds the id.
            let (_, cell) = text.split_once(&format!("id=\"s{flow}\"")).unwrap_or_else(|| panic!("no cell of flow {flow}: {text}"));
            said.push(json!(cell.split("parent=\"").nth(1).and_then(|rest| rest.split('"').next()).unwrap()));
        }
        said
    };
    let with = parents(doc(&c.s));
    assert_eq!(with[0].as_array().unwrap().iter().filter_map(Json::as_u64).sum::<u64>(), 2, "the fixture: both flows are written: {with:?}");
    assert_eq!(with, parents(&untied(doc(&c.s), &flows)));
}
