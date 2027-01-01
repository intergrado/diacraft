//! The mark of the window on a bent BPMN flow is where the line that is drawn is: the end of an association dragged onto the flow's own point shows its mark there, and let go
//! it stays on the mark. The flow leaves a task by its right side and enters the other by its top, so the middle of the line between its ends, where its master has its point, is off it.

use diacraft_engine::draw::{connection_points, connector_path};
use serde_json::{Value, json};

use crate::edit::guides::guides::press_and_drag;
use crate::edit::text::editing::{at, edit_window};
use crate::support::{Rest, Window, button, run_command};

/// The middle of the two tasks, and of the note that the association begins at.
const FIRST: P = (2.0, 7.0);
const SECOND: P = (6.0, 4.0);
const NOTE: P = (2.0, 2.0);

type P = (f64, f64);

fn execute(w: &mut Window, id: &str, params: Value) -> Value {
    let answer = w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"));
    w.rest();
    answer
}

fn drop(w: &mut Window, master: &str, (x, y): P) -> u32 {
    let answer = execute(w, "shape.drop", json!({"master": master, "stencil": "bpmn", "page": 1, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn path_of(w: &Window, id: u32) -> Vec<P> {
    connector_path(w.state().session().document().unwrap(), 1, id).unwrap().points
}

/// The connection point of `shape` that stands farthest toward `way`.
fn side(w: &Window, shape: u32, way: P) -> u32 {
    let points = connection_points(w.state().session().document().unwrap(), 1, shape);
    points.iter().max_by(|a, b| (a.x * way.0 + a.y * way.1).total_cmp(&(b.x * way.0 + b.y * way.1))).unwrap().index
}

/// Where the master of a flow has its point, beside the line: read with the flow on a locked layer, where a flow keeps the point it has. The layer is left open.
fn masters_place(w: &mut Window, flow: u32) -> P {
    execute(w, "layer.add", json!({"page": 1, "name": "Held"}));
    execute(w, "layer.assign", json!({"page": 1, "ids": [flow], "layers": ["Held"]}));
    execute(w, "layer.set", json!({"page": 1, "layer": "Held", "lock": true}));
    let point = connection_points(w.state().session().document().unwrap(), 1, flow)[0];
    execute(w, "layer.set", json!({"page": 1, "layer": "Held", "lock": false}));
    (point.x, point.y)
}

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

/// The place half way along `path`.
fn half_way(path: &[P]) -> P {
    let length = |w: &[P]| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
    let mut left = path.windows(2).map(length).sum::<f64>() / 2.0;
    for leg in path.windows(2) {
        let long = length(leg);
        if left <= long {
            let t = if long > 0.0 { left / long } else { 0.0 };
            return (leg[0].0 + (leg[1].0 - leg[0].0) * t, leg[0].1 + (leg[1].1 - leg[0].1) * t);
        }
        left -= long;
    }
    *path.last().unwrap()
}

/// A window with a flow of one bend and an association whose begin is a note and whose end is free. → the window, the flow and the association.
fn bent_flow() -> (Window, u32, u32) {
    let mut w = edit_window([1400.0, 900.0]);
    run_command(&mut w, "view.fitPage", json!({}));
    let (first, second, note) = (drop(&mut w, "bpmn.task", FIRST), drop(&mut w, "bpmn.task", SECOND), drop(&mut w, "bpmn.text-annotation", NOTE));
    let flow = drop(&mut w, "bpmn.sequence-flow", (4.0, 9.0));
    for (end, task, way) in [("begin", first, (1.0, 0.0)), ("end", second, (0.0, 1.0))] {
        let point = side(&w, task, way);
        execute(&mut w, "connector.reconnect", json!({"id": flow, "end": end, "target": {"id": task, "point": point}}));
    }
    let association = drop(&mut w, "bpmn.association", (6.0, 6.0));
    execute(&mut w, "connector.reconnect", json!({"id": association, "end": "begin", "target": {"id": note}}));
    execute(&mut w, "connector.reconnect", json!({"id": association, "end": "end", "target": {"x": 3.5, "y": 3.0}}));
    assert_eq!(path_of(&w, flow).len(), 3, "the flow has one bend: {:?}", path_of(&w, flow));
    (w, flow, association)
}

/// Drags the end of the association to the place `to` of the page, reads the mark while the button is held, lets go, and returns the mark with the shape and point it says.
fn drag_end_to(w: &mut Window, association: u32, to: P) -> (P, Option<(u32, Option<u32>)>) {
    run_command(w, "tool.pointer", json!({}));
    run_command(w, "edit.select", json!({"ids": [association]}));
    w.rest();
    let from = w.state().connector_end_point(association, true).expect("an end handle");
    let to = at(w, to.0, to.1);
    press_and_drag(w, from, to);
    let preview = w.state().drag_preview().expect("the drag is on");
    let mark = (preview.end.expect("the end is shown"), preview.end_glued);
    button(w, to, false);
    w.rest();
    mark
}

fn glued_to(w: &Window, association: u32) -> Option<(u32, u32)> {
    let page = w.state().session().document().unwrap().pages.get(0).unwrap();
    let mut rows = page.connects.iter();
    let row = rows.find(|row| row.from_sheet == association && row.from_cell.as_deref() == Some("EndX"));
    row.map(|row| (row.to_sheet, row.to_part.unwrap_or(0)))
}

#[test]
fn the_mark_on_a_bent_flow_is_on_the_line_and_the_end_let_go_there_is_glued_where_the_mark_was() {
    let (mut w, flow, association) = bent_flow();
    let half = half_way(&path_of(&w, flow));
    let (mark, on) = drag_end_to(&mut w, association, (half.0, half.1 + 0.02));
    assert_eq!(on, Some((flow, Some(0))), "the flow's own point is taken");
    assert!(near(mark, half), "the mark is half way along the line: {mark:?}, not {half:?} on {:?}", path_of(&w, flow));
    assert_eq!(glued_to(&w, association), Some((flow, 100)));
    let end = *path_of(&w, association).last().unwrap();
    assert!(near(end, mark), "the end is where the mark was: {end:?}, not {mark:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn an_end_let_go_beside_a_bent_flow_stays_where_its_mark_was() {
    let (mut w, flow, association) = bent_flow();
    let beside = masters_place(&mut w, flow);
    let (mark, _) = drag_end_to(&mut w, association, beside);
    let drawn = *path_of(&w, association).last().unwrap();
    assert!(near(drawn, mark), "the end is where the mark was: {drawn:?}, not {mark:?}, on the flow {:?}", path_of(&w, flow));
    assert_eq!(w.state().ui_panics(), 0);
}
