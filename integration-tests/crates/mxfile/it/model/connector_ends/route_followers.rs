//! A connector's label and its curve go by the route draw.io draws: they are as on a connector with no edge style that
//! runs through that route's bends as its waypoints.

use diacraft_doc::Shape;

use crate::model::edge_vectors::{route, way};
use crate::model::mapping_vectors::shapes_model::{S, read_cells, top, vtx};

/// The connector `id` from the box `a` to the box `b`, fixed at the right of each, with a label.
fn labelled(id: &str, style: &str, inside: &str) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"mid\" style=\"exitX=1;exitY=0.5;entryX=1;entryY=0.5;{style}\" edge=\"1\" parent=\"1\" source=\"a\" target=\"b\"><mxGeometry relative=\"1\" as=\"geometry\">{inside}</mxGeometry></mxCell>"
    )
}

/// Where the route and the label of a connector are, in its own frame and on the page.
fn places(connector: &Shape) -> (Vec<(f64, f64)>, Vec<f64>) {
    let cells = ["BeginX", "BeginY", "EndX", "EndY", "TxtPinX", "TxtPinY"];
    (route(connector), cells.iter().map(|name| S(connector).n(name)).collect())
}

#[test]
fn a_label_and_a_curve_go_by_the_route_draw_io_draws() {
    let boxes = format!("{}{}", vtx("a", "1", "", 100.0, 100.0, 100.0, 60.0), vtx("b", "1", "", 300.0, 300.0, 100.0, 60.0));
    let bends = way(&[(440.0, 130.0), (440.0, 330.0)]);
    for curved in ["", "curved=1;"] {
        let styled = labelled("e", &format!("edgeStyle=orthogonalEdgeStyle;jettySize=40;{curved}"), "");
        let through = labelled("w", &format!("edgeStyle=none;{curved}"), &bends);
        let read = read_cells(&format!("{boxes}{styled}{through}"));
        let connectors: Vec<_> = top(&read).into_iter().filter(|s| s.sheet.cells.contains_key("BeginX")).collect();
        let [styled, through] = connectors.as_slice() else { panic!("two connectors") };
        let ((a, at), (b, want)) = (places(styled), places(through));
        assert_eq!(a.len(), b.len(), "{curved}: {a:?} is not {b:?}");
        assert!(a.iter().zip(&b).all(|(a, b)| (a.0 - b.0).hypot(a.1 - b.1) <= 0.5), "{curved}: {a:?} is not {b:?}");
        assert!(at.iter().zip(&want).all(|(a, b)| (a - b).abs() <= 0.005), "{curved}: {at:?} is not {want:?}");
    }
}
