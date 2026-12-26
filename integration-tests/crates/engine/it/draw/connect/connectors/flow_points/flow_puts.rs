//! Whatever is put on a BPMN flow sits on the line that is drawn: the envelope that is pinned to a flow, and the place the flow's own point is read at.

use std::sync::Arc;

use diacraft_doc::formula_glue::derive_document;
use diacraft_doc::{CellAddr, RowKey};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, connector_path};
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, num};
use crate::{blank_session, check_session, run};

const LEFT: P = (-1.0, 0.0);
const RIGHT: P = (1.0, 0.0);
const UP: P = (0.0, 1.0);

/// A flow with no bend, one with one bend and one with three. The third is what a flow leaves a task by to reach a place behind it: its legs are of unequal length, so that half way along
/// it is nowhere near the middle of the line between its ends.
const LAYOUTS: [Layout; 3] =
    [(((2.0, 4.0), RIGHT), ((6.0, 4.0), LEFT), 0), (((2.0, 6.0), RIGHT), ((6.0, 3.0), UP), 1), (((5.0, 7.0), RIGHT), ((2.0, 3.0), UP), 3)];

type P = (f64, f64);

/// Where the two tasks of a flow stand, and the side of each that the flow leaves or enters by.
type Layout = ((P, P), (P, P), usize);

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

fn path_of(s: &Session, id: u32) -> Vec<P> {
    connector_path(doc(s), 1, id).unwrap().points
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

/// Where the master of a flow has its point, beside the line: read with the flow on a locked layer, where a flow keeps the point it has. The layer is left open.
fn masters_place(s: &mut Session, flow: u32) -> P {
    run(s, "layer.add", json!({"page": 1, "name": "Held"}));
    run(s, "layer.assign", json!({"page": 1, "ids": [flow], "layers": ["Held"]}));
    run(s, "layer.set", json!({"page": 1, "layer": "Held", "lock": true}));
    let point = connection_points(doc(s), 1, flow)[0];
    run(s, "layer.set", json!({"page": 1, "layer": "Held", "lock": false}));
    (point.x, point.y)
}

fn apart(a: P, b: P) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// The connection point of `shape` that stands farthest toward `way`; of several as far, the lowest or the leftmost, so that two shapes side by side give points at one height.
fn side(s: &Session, shape: u32, way: P) -> u32 {
    let points = connection_points(doc(s), 1, shape);
    let toward = |x: f64, y: f64| x * way.0 + y * way.1;
    let farthest = points.iter().map(|p| toward(p.x, p.y)).fold(f64::MIN, f64::max);
    let along = |x: f64, y: f64| x * way.1.abs() + y * way.0.abs();
    let as_far = points.iter().filter(|p| farthest - toward(p.x, p.y) < 1.0e-6);
    as_far.min_by(|a, b| along(a.x, a.y).total_cmp(&along(b.x, b.y))).unwrap().index
}

/// A sequence flow between two tasks, as `layout` says. → the flow and the task it ends at.
fn flow_between(s: &mut Session, (from, to, corners): Layout) -> (u32, u32) {
    let first = drop_shape(s, "bpmn.task", from.0.0, from.0.1);
    let second = drop_shape(s, "bpmn.task", to.0.0, to.0.1);
    let flow = drop_shape(s, "bpmn.sequence-flow", 4.0, 9.0);
    for (end, task, way) in [("begin", first, from.1), ("end", second, to.1)] {
        let point = side(s, task, way);
        run(s, "connector.reconnect", json!({"id": flow, "end": end, "target": {"id": task, "point": point}}));
    }
    let path = path_of(s, flow);
    assert_eq!(path.len(), corners + 2, "the flow of this layout has {corners} corners: {path:?}");
    (flow, second)
}

/// Glues the pin of the envelope to the flow's own point, by the formulas that a file of a message flow has.
fn pin(s: &mut Session, envelope: u32, flow: u32) {
    let point = format!("LOCTOPAR(PNT(Sheet.{flow}!Connections.X1,Sheet.{flow}!Connections.Y1),Sheet.{flow}!EventXFMod,EventXFMod)");
    for (cell, pick) in [("PinX", "PNTX"), ("PinY", "PNTY")] {
        run(s, "sheet.set_cell", json!({"page": 1, "id": envelope, "cell": cell, "formula": format!("{pick}({point})+0DL")}));
    }
}

fn pin_of(s: &Session, id: u32) -> P {
    (num(doc(s), id, "PinX"), num(doc(s), id, "PinY"))
}

/// The own point of a flow as the file holds it: the places a `Connection` row has, set back to the master's, as a drawing saved by an earlier DiaCraft has them.
fn give_back_the_masters_point(s: &mut Session, flow: u32) {
    let done = s.edit("test: a drawing with the points of the masters", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|shape| shape.id == flow).unwrap();
        let sheet = Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(at).unwrap()).sheet);
        for name in ["X", "Y", "DirX", "DirY"] {
            sheet.remove_cell(&CellAddr::in_row("Connection", None, RowKey::Ix(0), name));
        }
        // What an open works out from the formulas of the pins.
        derive_document(doc);
        Ok(())
    });
    done.unwrap();
}

#[test]
fn an_envelope_pinned_to_a_flow_sits_on_the_line_that_is_drawn() {
    for layout in LAYOUTS {
        let mut s = blank_session();
        let (flow, to) = flow_between(&mut s, layout);
        let corners = layout.2;
        let half = half_way(&path_of(&s, flow));
        if corners > 0 {
            let beside = masters_place(&mut s, flow);
            assert!(apart(half, beside) > 0.05, "the master's point is off the line with {corners} corners: {half:?} {beside:?}");
        }
        let envelope = drop_shape(&mut s, "bpmn.message", 1.0, 1.0);
        pin(&mut s, envelope, flow);
        assert!(near(pin_of(&s, envelope), half), "{corners} corners: {:?}, not {half:?} on {:?}", pin_of(&s, envelope), path_of(&s, flow));
        run(&mut s, "shape.move", json!({"ids": [to], "dx": 0.5, "dy": -0.5}));
        let half = half_way(&path_of(&s, flow));
        assert!(near(pin_of(&s, envelope), half), "{corners} corners, moved: {:?}, not {half:?} on {:?}", pin_of(&s, envelope), path_of(&s, flow));
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn an_envelope_of_an_older_drawing_goes_onto_the_line_when_a_shape_at_an_end_of_the_flow_moves() {
    for layout in &LAYOUTS[1..] {
        let mut s = blank_session();
        let (flow, to) = flow_between(&mut s, *layout);
        let envelope = drop_shape(&mut s, "bpmn.message", 1.0, 1.0);
        pin(&mut s, envelope, flow);
        give_back_the_masters_point(&mut s, flow);
        run(&mut s, "shape.move", json!({"ids": [to], "dx": 0.5, "dy": -0.5}));
        let half = half_way(&path_of(&s, flow));
        assert!(near(pin_of(&s, envelope), half), "{:?}: {:?}, not {half:?} on {:?}", layout.2, pin_of(&s, envelope), path_of(&s, flow));
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_flow_reads_its_own_point_on_its_line_before_anything_is_glued_to_it() {
    for layout in &LAYOUTS[1..] {
        let mut s = blank_session();
        let (flow, _) = flow_between(&mut s, *layout);
        let before = doc(&s).clone();
        let half = half_way(&path_of(&s, flow));
        let point = connection_points(doc(&s), 1, flow)[0];
        assert!(near((point.x, point.y), half), "{:?}, not {half:?} on {:?}", (point.x, point.y), path_of(&s, flow));
        assert!(near((point.dir_x, point.dir_y), (0.0, 0.0)), "a line may come to it from any side");
        assert_eq!(*doc(&s), before, "reading writes nothing");
        // A flow on a locked layer keeps the point it has: gluing to it moves nothing.
        let kept = masters_place(&mut s, flow);
        assert!(apart(kept, half) > 0.05, "a locked flow keeps the point of its master: {kept:?}");
    }
}
