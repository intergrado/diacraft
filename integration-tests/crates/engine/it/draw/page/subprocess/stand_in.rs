//! The shape Create from Selection leaves on the overview: where it stands, its master, and what holds it.

use std::collections::BTreeSet;

use diacraft_engine::draw::{EndGlue, connector_info};

use super::move_out::{at, boxed, move_out, on_page, pin, size_of_a_drop, there, thin};
use super::*;

/// The name of the master a shape of the first page is made from.
fn master_of(s: &Session, id: u32) -> String {
    let page = doc(s).page(1).unwrap();
    let master = page.shapes.iter().find(|shape| shape.id == id).and_then(|shape| shape.master).unwrap();
    let master = doc(s).master(master).unwrap();
    master.name_u.as_deref().or(master.name.as_deref()).unwrap().to_owned()
}

pub(super) fn join(s: &mut Session, from: u32, to: u32) -> u32 {
    number(&run(s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}}))["id"])
}

/// The shapes a container of the first page holds.
fn members(s: &mut Session, id: u32) -> Vec<u32> {
    let said = run(s, "container.info", json!({"page": 1, "ids": [id]}));
    said["containers"][0]["members"].as_array().unwrap().iter().map(number).collect()
}

/// The four processes A, B, C and D with the connectors `flows`, each from one letter to another, drawn in that order.
fn joined(flows: &[&str]) -> (Session, [u32; 4]) {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 8.5, "height": 11}));
    let shapes = [1.5, 3.5, 5.5, 7.5].map(|x| drop_shape(&mut s, "process", x, 8.0));
    for flow in flows {
        let [from, to] = [0, 1].map(|n| shapes["ABCD".find(flow.as_bytes()[n] as char).unwrap()]);
        join(&mut s, from, to);
    }
    (s, shapes)
}

#[test]
fn spp_v33_the_place_comes_from_the_flows_that_cross() {
    let (first, second, middle) = (3.5, 5.5, 4.5);
    for (flows, moved, place) in [
        (vec!["AB", "BC"], "AB", first),
        (vec!["BC"], "BC", middle),
        (vec![], "BC", middle),
        // A flow comes in at both: the one selected first, in whatever order the connectors were drawn.
        (vec!["AB", "DC"], "BC", first),
        (vec!["DC", "AB"], "BC", first),
        (vec!["AB", "DC"], "CB", second),
        // Flows only go out, from both.
        (vec!["BA", "CD"], "BC", first),
        (vec!["CD", "BA"], "BC", first),
        (vec!["BA", "CD"], "CB", second),
        // One of the two is reached, and the order of the selection does not count.
        (vec!["AB", "CD"], "CB", first),
        (vec!["BC", "CB"], "BC", middle),
        (vec!["BC", "CB", "CD"], "BC", second),
    ] {
        let (mut s, shapes) = joined(&flows);
        let ids: Vec<u32> = moved.chars().map(|letter| shapes["ABCD".find(letter).unwrap()]).collect();
        let got = move_out(&mut s, &ids);
        at(pin(&s, 1, number(&got["id"])), (place, 8.0), &format!("{flows:?}, {moved} moved"));
    }
}

/// Of the steps that one selected container brings, the first in drawing order that a flow reaches counts, and a step selected before the container counts before all of them.
#[test]
fn spp_r32_a_step_that_a_container_brings_counts_as_selected_with_it() {
    for (first, place) in [("container", 3.5), ("step", 7.5)] {
        let (mut s, [a, b, c, last]) = joined(&[]);
        for to in [last, b, c] {
            join(&mut s, a, to);
        }
        let k = number(&run(&mut s, "container.add", json!({"ids": [b, c]}))["id"]);
        let ids = if first == "container" { [k, last] } else { [last, k] };
        let got = move_out(&mut s, &ids);
        at(pin(&s, 1, number(&got["id"])), (place, 8.0), first);
    }
}

#[test]
fn spp_v10_the_order_of_the_selection_does_not_count_and_the_direction_of_the_flow_does() {
    let mut d = thin();
    let [_, b, c, _] = d.shapes;
    let got = move_out(&mut d.s, &[c, b]);
    at(pin(&d.s, 1, number(&got["id"])), (3.5, 8.0), "the place of B, where the flow comes in");
    let target = number(&got["target"]);
    at(pin(&d.s, target, there(&got, "moved", b)), (1.753_472_2, 9.371_527_8), "B, as with the other order");
    let (mut s, [_, b, c, _]) = joined(&["BA", "CB", "DC"]);
    let got = move_out(&mut s, &[b, c]);
    at(pin(&s, 1, number(&got["id"])), (5.5, 8.0), "the place of C, where the flow comes in now");
}

#[test]
fn spp_r32_a_connector_to_a_free_end_or_to_another_connector_does_not_count_for_the_place() {
    let (mut s, [_, b, c, last]) = joined(&["CD"]);
    // Drawn before it would count, were it to: an end that comes in from nowhere, and a flow from another connector.
    let flow = connector_of(&s, c, last);
    run(&mut s, "connector.add", json!({"from": {"x": 1, "y": 5}, "to": {"id": b}}));
    run(&mut s, "connector.add", json!({"from": {"id": flow}, "to": {"id": b}}));
    let got = move_out(&mut s, &[b, c]);
    at(pin(&s, 1, number(&got["id"])), (5.5, 8.0), "only the flow from C to D crosses");
    assert_eq!(got["reglued"].as_array().unwrap().len(), 3, "all three are glued again: {got}");
}

/// The connector of the first page from one shape to another.
fn connector_of(s: &Session, from: u32, to: u32) -> u32 {
    let ends = |id: u32| {
        let info = connector_info(doc(s), 1, id);
        (info.begin.map(EndGlue::shape), info.end.map(EndGlue::shape))
    };
    on_page(s, 1).into_iter().find(|id| ends(*id) == (Some(from), Some(to))).unwrap()
}

#[test]
fn spp_r32_a_step_in_a_group_gives_the_groups_place_and_a_turned_one_its_upright_middle() {
    let (mut s, [a, b, c, last]) = joined(&["AB"]);
    let group = number(&run(&mut s, "shape.group", json!({"ids": [b, c]}))["id"]);
    let got = move_out(&mut s, &[group, last]);
    at(pin(&s, 1, number(&got["id"])), (4.5, 8.0), "the middle of the group that holds B");
    assert_eq!(connector_info(doc(&s), 1, connector_of(&s, a, number(&got["id"]))).end, Some(EndGlue::Whole { shape: number(&got["id"]) }));
    let (mut s, [_, b, c, _]) = joined(&["AB"]);
    run(&mut s, "sheet.set_cell", json!({"id": b, "cell": "LocPinX", "formula": "0"}));
    run(&mut s, "sheet.set_cell", json!({"id": b, "cell": "Angle", "formula": "30 deg"}));
    let [left, bottom, right, top] = boxed(&s, 1, b);
    let got = move_out(&mut s, &[b, c]);
    let id = number(&got["id"]);
    at(pin(&s, 1, id), (left.midpoint(right), bottom.midpoint(top)), "the middle of B's upright box");
    let [left, bottom, right, top] = boxed(&s, 1, id);
    at((right - left, top - bottom), size_of_a_drop("predefined_process"), "the shape left is not turned");
}

#[test]
fn spp_r32_the_containers_that_held_the_step_hold_the_shape_left() {
    let mut d = thin();
    let ([a, b, c, _], [flow, ..]) = (d.shapes, d.connectors);
    let inner = number(&run(&mut d.s, "container.add", json!({"ids": [b]}))["id"]);
    let outer = number(&run(&mut d.s, "container.add", json!({"ids": [a, inner]}))["id"]);
    let id = number(&move_out(&mut d.s, &[b, c])["id"]);
    // The flow from A to the shape left is in the container that holds both.
    assert_eq!((members(&mut d.s, inner), members(&mut d.s, outer)), (vec![id], vec![a, inner, flow]), "the innermost that stays");
    check_session(&d.s).unwrap();
    run(&mut d.s, "edit.undo", json!({}));
    let id = number(&move_out(&mut d.s, &[inner, c])["id"]);
    let held: BTreeSet<u32> = members(&mut d.s, outer).into_iter().collect();
    assert_eq!(held, BTreeSet::from([a, id, flow]), "the container that held it goes, and the one round that stays");
    run(&mut d.s, "edit.undo", json!({}));
    // With no flow that crosses, it joins what lies under it.
    for line in d.connectors {
        run(&mut d.s, "shape.delete", json!({"ids": [line]}));
    }
    let under = number(&run(&mut d.s, "container.add", json!({"x": 4.5, "y": 8, "width": 1.5, "height": 2}))["id"]);
    let id = number(&move_out(&mut d.s, &[b, c])["id"]);
    at(pin(&d.s, 1, id), (4.5, 8.0), "midway between B and C");
    assert_eq!(members(&mut d.s, under), [id]);
}

#[test]
fn spp_r32_the_shape_left_is_on_the_active_layers_and_nothing_moves_to_make_room() {
    let mut d = thin();
    let [a, b, c, last] = d.shapes;
    run(&mut d.s, "layer.add", json!({"name": "Now"}));
    run(&mut d.s, "layer.set", json!({"layer": "Now", "active": true}));
    let near = drop_shape(&mut d.s, "process", 3.9, 7.6);
    let old = [a, last, near].map(|id| pin(&d.s, 1, id));
    let id = number(&move_out(&mut d.s, &[b, c])["id"]);
    assert_eq!([a, last, near].map(|id| pin(&d.s, 1, id)), old);
    // A drop of a master that names a layer goes there, and one of a master that names none on the active layers.
    let dropped = drop_shape(&mut d.s, "predefined_process", 3.5, 4.0);
    assert_eq!(cell(&mut d.s, 1, id, "LayerMember"), cell(&mut d.s, 1, dropped, "LayerMember"), "the layers of a drop");
    run(&mut d.s, "edit.undo", json!({}));
    run(&mut d.s, "edit.undo", json!({}));
    let layers = run(&mut d.s, "layer.list", json!({"page": 1}))["layers"].clone();
    let now = layers.as_array().unwrap().iter().find(|layer| layer["name"] == "Now").and_then(|layer| layer["id"].as_u64()).unwrap();
    let got = run(&mut d.s, "process.move_to_subprocess", json!({"ids": [b, c], "master": "rectangle"}));
    let on = cell(&mut d.s, 1, number(&got["id"]), "LayerMember");
    let on = on.as_str().map_or_else(|| on.to_string(), str::to_owned);
    assert_eq!(on, now.to_string(), "the active layer: {layers}");
}

/// A BPMN pool of one lane with a start event, two Tasks and an end event, joined in a row. → the session, the lane, the four steps and the three flows.
fn pool() -> (Session, u32, [u32; 4], [u32; 3]) {
    let mut s = blank_session();
    drop_shape(&mut s, "bpmn.pool", 5.5, 4.0);
    let lane = number(&run(&mut s, "swimlane.info", json!({}))["structures"][0]["lanes"][0]["id"]);
    let [left, bottom, right, top] = boxed(&s, 1, lane);
    let (y, step) = (bottom.midpoint(top), (right - left) / 5.0);
    let mut x = left;
    let steps = ["bpmn.start-event", "bpmn.task", "bpmn.task", "bpmn.end-event"].map(|master| {
        x += step;
        drop_shape(&mut s, master, x, y)
    });
    let flows = [(0, 1), (1, 2), (2, 3)].map(|(from, to)| join(&mut s, steps[from], steps[to]));
    (s, lane, steps, flows)
}

#[test]
fn spp_v18_tasks_out_of_a_pool_arrive_with_no_pool_and_leave_a_sub_process_in_its_lane() {
    let (mut s, lane, [start, t1, t2, end], [f1, f2, f3]) = pool();
    let place = pin(&s, 1, t1);
    assert!(members(&mut s, lane).contains(&t1), "the lane holds the Tasks");
    // The border a Task shows has the drawing's own line, 0.01 in: the group's `LineWeight` draws nothing, and the thick border among its members shows for a Call Activity.
    let half = 0.01 / 2.0;
    let got = move_out(&mut s, &[t1, t2]);
    let (id, target) = (number(&got["id"]), number(&got["target"]));
    assert_eq!(on_page(&s, target), [there(&got, "moved", t1), there(&got, "moved", t2), there(&got, "moved", f2)], "no pool and no lane: {got}");
    let corner = boxed(&s, target, there(&got, "moved", t1));
    let height = run(&mut s, "page.setup", json!({"page": target}))["height"].as_f64().unwrap();
    at((corner[0] - half, height - corner[3] - half), (1.25, 1.25), "the corner of the block");
    assert_eq!(master_of(&s, id), "Sub-Process");
    assert_eq!(
        (cell(&mut s, 1, id, "Prop.BpmnActivityType").as_str(), truth(&cell(&mut s, 1, id, "Prop.BpmnIsCollapsed"))),
        (Some("Sub-Process"), true)
    );
    at(pin(&s, 1, id), place, "the shape left, at the place of the first Task");
    let held = members(&mut s, lane);
    assert!(held.contains(&id) && held.contains(&start) && held.contains(&end) && !held.contains(&t1), "{held:?}");
    assert_eq!(connector_of(&s, start, id), f1);
    assert_eq!(connector_of(&s, id, end), f3);
    let notes = got["notes"].as_array().unwrap();
    assert_eq!(notes.len(), 1, "{got}");
    assert_eq!(
        notes[0].as_str(),
        Some(format!("2 shapes moved to page \"{}\". The pool stays here: a sub-process page has none.", got["name"].as_str().unwrap()).as_str())
    );
    check_session(&s).unwrap();
}

#[test]
fn spp_r30_the_thick_border_of_a_call_activity_counts_as_it_shows() {
    let mut s = blank_session();
    let [call, task] = [("bpmn.call-activity", 3.0), ("bpmn.task", 6.0)].map(|(master, x)| drop_shape(&mut s, master, x, 4.0));
    let got = move_out(&mut s, &[call, task]);
    let target = number(&got["target"]);
    let corner = boxed(&s, target, there(&got, "moved", call));
    let height = run(&mut s, "page.setup", json!({"page": target}))["height"].as_f64().unwrap();
    // Half of 2.25 pt, in inches.
    let half = 2.25 / 144.0;
    at((corner[0] - half, height - corner[3] - half), (1.25, 1.25), "the corner of the block");
}

#[test]
fn spp_v18_two_tasks_joined_to_nothing_else_leave_a_sub_process_midway() {
    let mut s = blank_session();
    let [t1, t2] = [3.0, 6.0].map(|x| drop_shape(&mut s, "bpmn.task", x, 4.0));
    join(&mut s, t1, t2);
    let got = move_out(&mut s, &[t1, t2]);
    assert_eq!((master_of(&s, number(&got["id"])).as_str(), got["notes"].clone()), ("Sub-Process", json!([])), "{got}");
    at(pin(&s, 1, number(&got["id"])), (4.5, 4.0), "midway between them");
}

#[test]
fn spp_v19_the_drawing_can_name_the_master_and_a_program_can_too() {
    let mut d = thin();
    let [_, b, c, _] = d.shapes;
    let far = drop_shape(&mut d.s, "decision", 1.5, 2.0);
    run(&mut d.s, "sheet.add_section", json!({"document": true, "section": "User"}));
    run(&mut d.s, "sheet.add_row", json!({"document": true, "section": "User", "name": "msvSubprocessMaster"}));
    let decision = master_of(&d.s, far);
    for (named, master, notes) in [("\"decision\"", decision.as_str(), 0), ("\"None such\"", "Subprocess", 1), ("\"\"", "Subprocess", 0)] {
        run(&mut d.s, "sheet.set_cell", json!({"document": true, "cell": "User.msvSubprocessMaster", "formula": named}));
        let got = move_out(&mut d.s, &[b, c]);
        assert_eq!(master_of(&d.s, number(&got["id"])).as_str(), master, "{named}: {got}");
        assert_eq!(got["notes"].as_array().unwrap().len(), notes, "{named}: {got}");
        at(pin(&d.s, 1, number(&got["id"])), (3.5, 8.0), named);
        run(&mut d.s, "edit.undo", json!({}));
    }
    let got = run(&mut d.s, "process.move_to_subprocess", json!({"ids": [b, c], "master": "document"}));
    assert_eq!(master_of(&d.s, number(&got["id"])).as_str(), "Document", "{got}");
    run(&mut d.s, "edit.undo", json!({}));
    for master in ["bpmn.pool", "connectors.dynamic-connector", "none such"] {
        let words = refused(&mut d.s, "process.move_to_subprocess", json!({"ids": [b, c], "master": master}));
        assert!(words.contains(&format!("master `{master}`")), "{words}");
    }
}

#[test]
fn spp_r32_an_event_on_the_edge_of_an_activity_gives_the_activitys_place() {
    let mut s = blank_session();
    let big = drop_shape(&mut s, "bpmn.expanded-sub-process", 4.0, 5.0);
    let [event, task] = [("bpmn.intermediate-event", 4.0), ("bpmn.task", 9.0)].map(|(master, x)| drop_shape(&mut s, master, x, 2.0));
    run(&mut s, "container.attach_edge", json!({"id": event, "container": big, "edge": "bottom"}));
    let flow = join(&mut s, event, task);
    let next = drop_shape(&mut s, "bpmn.task", 9.0, 7.0);
    let place = pin(&s, 1, big);
    let got = move_out(&mut s, &[big, next]);
    there(&got, "moved", event);
    let id = number(&got["id"]);
    at(pin(&s, 1, id), place, "the middle of the activity and not of its event");
    assert_eq!(connector_of(&s, id, task), flow);
}
