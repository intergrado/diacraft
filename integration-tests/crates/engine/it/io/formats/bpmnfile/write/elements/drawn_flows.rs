//! A drawing that an earlier DiaCraft saved, with an association on the point that a flow's master has beside its line, is written as DiaCraft draws it after the first edit of what stands on
//! the flow. The export changes nothing in the drawing and tells nothing of it.

use std::sync::Arc;

use diacraft_doc::CellAddr;
use diacraft_engine::draw::{connection_points, connector_path};
use serde_json::json;

use super::*;
use crate::draw::shapes::edit::num;

type P = (f64, f64);

/// The waypoints of the edge of the drawing's shape `id` on page 1.
fn waypoints(out: &Out, id: u32) -> Vec<P> {
    let name = format!("flow_1_{id}");
    let mut edges = everything(&out.root).into_iter().filter(|el| el.is("BPMNEdge") && el.attr("bpmnElement") == Some(name.as_str()));
    let edge = edges.next().unwrap_or_else(|| panic!("no edge of {name} in {:?}", out.root));
    let number = |el: &El, key: &str| el.attr(key).unwrap().parse::<f64>().unwrap();
    edge.elements().filter(|el| el.is("waypoint")).map(|el| (number(el, "x"), number(el, "y"))).collect()
}

fn path_of(d: &Drawing, id: u32) -> Vec<P> {
    connector_path(d.doc(), 1, id).unwrap().points
}

/// The connection point of `shape` that stands farthest toward `way`.
fn side(d: &Drawing, shape: u32, way: P) -> u32 {
    let points = connection_points(d.doc(), 1, shape);
    points.iter().max_by(|a, b| (a.x * way.0 + a.y * way.1).total_cmp(&(b.x * way.0 + b.y * way.1))).unwrap().index
}

/// How far the place `p` is from the line `path`.
fn off(path: &[P], p: P) -> f64 {
    let from_leg = |leg: &[P]| {
        let (a, ab) = (leg[0], (leg[1].0 - leg[0].0, leg[1].1 - leg[0].1));
        let squared = ab.0 * ab.0 + ab.1 * ab.1;
        let t = if squared > 0.0 { (((p.0 - a.0) * ab.0 + (p.1 - a.1) * ab.1) / squared).clamp(0.0, 1.0) } else { 0.0 };
        (p.0 - a.0 - ab.0 * t).hypot(p.1 - a.1 - ab.1 * t)
    };
    path.windows(2).map(from_leg).fold(f64::INFINITY, f64::min)
}

#[test]
fn an_association_of_an_older_drawing_is_written_as_it_is_drawn_after_an_edit() {
    let mut d = Drawing::new();
    let first = d.drop_at(1, "task", "First", [2.0, 7.0]);
    let second = d.drop_at(1, "task", "Second", [6.0, 4.0]);
    let note = d.drop_at(1, "text-annotation", "Why", [2.0, 2.0]);
    let ends = [(first, (1.0, 0.0)), (second, (0.0, 1.0))].map(|(task, way)| json!({"id": task, "point": side(&d, task, way)}));
    let flow = d.line(1, "sequence-flow", "", ends);
    assert_eq!(path_of(&d, flow).len(), 3, "the flow has one bend: {:?}", path_of(&d, flow));
    // What an earlier DiaCraft left: the association goes to the point where the master has it, and the flow holds no formula of its own for it. A flow on a locked layer keeps the point it
    // has, so the association is drawn to it while the flow is on one; then the flow is taken off the layer, with nothing routed again.
    run(&mut d.s, "layer.add", json!({"page": 1, "name": "Held"}));
    run(&mut d.s, "layer.assign", json!({"page": 1, "ids": [flow], "layers": ["Held"]}));
    run(&mut d.s, "layer.set", json!({"page": 1, "layer": "Held", "lock": true}));
    let association = d.line(1, "association", "", [json!({"id": note}), json!({"id": flow, "point": 0})]);
    d.by_hand(|doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|shape| shape.id == flow).unwrap();
        let sheet = Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(at).unwrap()).sheet);
        sheet.remove_cell(&CellAddr::direct("LayerMember"));
    });
    let end_of = |d: &Drawing| (num(d.doc(), association, "EndX"), num(d.doc(), association, "EndY"));
    let line = path_of(&d, flow);
    assert!(off(&line, end_of(&d)) > 0.05, "the drawing is as it was saved, its association beside the line: {:?} on {line:?}", end_of(&d));

    let before = d.export();
    run(&mut d.s, "shape.move", json!({"page": 1, "ids": [note], "dx": 0.25, "dy": 0.0}));
    run(&mut d.s, "shape.move", json!({"page": 1, "ids": [note], "dx": -0.25, "dy": 0.0}));
    assert!(off(&line, end_of(&d)) < 1.0e-6, "the edit put the end on the line: {:?} on {line:?}", end_of(&d));
    let after = d.export();

    let (old, new) = (waypoints(&before, association), waypoints(&after, association));
    assert!(
        old.len() == new.len() && old.iter().zip(&new).all(|(a, b)| (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6),
        "{old:?}, not {new:?}"
    );
    assert_eq!(before.classes(), after.classes(), "nothing is told of it");
}
