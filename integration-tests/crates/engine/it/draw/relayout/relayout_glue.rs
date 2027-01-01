//! Re-Layout Page leaves every glued end as it is, a connection point or the whole of a shape, and routes each connector again. The connectors of a selection alone take
//! the routing style, and an org chart still glues its own connectors.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::draw::{EndGlue, PathStyle, connector_info, connector_style, shape_corners};
use serde_json::{Value, json};

use crate::draw::relayout::relayout::join;
use crate::draw::route::route_around::{box_of, drawn, enters, number_or_zero};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run, snapshot};

const LAYOUTS: [&str; 5] = ["flowchart", "hierarchy", "compact_tree", "radial", "circular"];

type P = (f64, f64);

/// Where the two ends of a connector are glued.
type Glued = [Option<EndGlue>; 2];

/// Five rectangles in a tree, a root over A and B, and A over C and D, with a second connector from the root to A. Three connectors are glued at chosen connection points, each on a side of
/// its shape that no layout would take, and two to the whole of both shapes. → the session, the shapes and the connectors, each with the shapes its two ends go to.
fn tree() -> (Session, Vec<u32>, Vec<(u32, u32, u32)>) {
    let mut s = blank_session();
    let at = [(4.0, 8.0), (2.0, 6.0), (7.0, 6.0), (1.0, 4.0), (3.0, 4.0)];
    let shapes: Vec<u32> = at.iter().map(|&(x, y)| drop_shape(&mut s, "rectangle", x, y)).collect();
    let joined = [(0, 1, Some((3, 3))), (0, 2, Some((1, 1))), (1, 3, Some((3, 3))), (1, 4, None), (0, 1, None)];
    let wires = joined
        .into_iter()
        .map(|(a, b, points)| {
            let (from, to) = (shapes[a], shapes[b]);
            let end = |id: u32, point: Option<u32>| point.map_or_else(|| json!({"id": id}), |point| json!({"id": id, "point": point}));
            let (p, q) = (points.map(|p| p.0), points.map(|p| p.1));
            (id_of(&run(&mut s, "connector.add", json!({"from": end(from, p), "to": end(to, q)}))), from, to)
        })
        .collect();
    (s, shapes, wires)
}

fn glued(d: &Document, wires: &[(u32, u32, u32)]) -> Vec<Glued> {
    wires
        .iter()
        .map(|&(wire, ..)| {
            let info = connector_info(d, 1, wire);
            [info.begin, info.end]
        })
        .collect()
}

/// Lays the page out in `style`.
fn lay_out(s: &mut Session, style: &str) -> Value {
    run(s, "page.relayout", json!({"style": style, "spacing": 0.5}))
}

#[test]
fn every_layout_leaves_every_glued_end_as_it_is_and_routes_round_the_shapes_it_joins() {
    for style in LAYOUTS {
        let (mut s, _, wires) = tree();
        let before = glued(doc(&s), &wires);
        assert!(before.iter().flatten().all(Option::is_some), "ten ends glued: {before:?}");
        let steps = snapshot(&s).undo_steps;
        let answer = lay_out(&mut s, style);
        assert_eq!(snapshot(&s).undo_steps, steps + 1, "{style}: one step");
        let d = doc(&s);
        assert_eq!(glued(d, &wires), before, "{style}: every end stays glued where it was");
        assert_eq!(answer["routed"], 5, "{style}: every connector is routed again: {answer}");
        assert!(answer.get("not_reglued").is_none(), "{style}: no end is glued again, so there is nothing to count: {answer}");
        for &(wire, from, to) in &wires {
            let path = drawn(d, wire);
            for id in [from, to] {
                assert!(enters(&path, box_of(d, id)).is_none(), "{style}: connector {wire} goes into shape {id}: {path:?}");
            }
        }
        check_session(&s).unwrap();
    }
}

#[test]
fn a_second_layout_of_the_same_kind_changes_nothing() {
    for style in LAYOUTS {
        let (mut s, ..) = tree();
        lay_out(&mut s, style);
        let made = snapshot(&s);
        let again = lay_out(&mut s, style);
        assert_eq!(again["moved"], 0, "{style}: {again}");
        let now = snapshot(&s);
        assert_eq!(now.undo_steps, made.undo_steps, "{style}: a layout that is made already is no edit");
        assert!(now.document == made.document, "{style}: the drawing is as the first layout left it");
    }
}

/// Five rectangles in a chain, joined by four connectors.
fn chain() -> (Session, Vec<u32>, Vec<u32>) {
    let mut s = blank_session();
    let shapes: Vec<u32> = (0..5).map(|i| drop_shape(&mut s, "rectangle", 1.0 + 2.0 * f64::from(i), 4.0)).collect();
    let wires = shapes.windows(2).map(|w| join(&mut s, w[0], w[1])).collect();
    (s, shapes, wires)
}

/// The own `ShapeRouteStyle` and `ConLineRouteExt` of each connector.
fn own(d: &Document, wires: &[u32]) -> Vec<[f64; 2]> {
    wires.iter().map(|&w| ["ShapeRouteStyle", "ConLineRouteExt"].map(|name| number_or_zero(d, w, name))).collect()
}

fn drawn_as(d: &Document, wires: &[u32]) -> Vec<PathStyle> {
    wires.iter().map(|&w| connector_style(d, 1, w).unwrap().draws).collect()
}

fn curved(ids: Option<&[u32]>) -> Value {
    let mut params = json!({"style": "flowchart", "direction": "top_to_bottom", "appearance": "curved", "apply_routing": true});
    if let (Some(map), Some(ids)) = (params.as_object_mut(), ids) {
        map.insert("ids".to_owned(), json!(ids));
    }
    params
}

#[test]
fn curved_on_a_selection_of_two_connectors_of_four_curves_those_two_and_no_other() {
    let (mut s, shapes, wires) = chain();
    let selected: Vec<u32> = shapes.iter().copied().chain([wires[0], wires[2]]).collect();
    let answer = run(&mut s, "page.relayout", curved(Some(&selected)));
    assert_eq!(answer["routed"], 4, "the connectors not selected are routed again too: {answer}");
    let d = doc(&s);
    assert_eq!(own(d, &wires), vec![[1.0, 2.0], [0.0, 0.0], [1.0, 2.0], [0.0, 0.0]], "only the selected connectors take the style");
    assert_eq!(drawn_as(d, &wires), [PathStyle::Curved, PathStyle::RightAngle, PathStyle::Curved, PathStyle::RightAngle]);
}

#[test]
fn curved_with_nothing_selected_curves_every_connector() {
    let (mut s, _, wires) = chain();
    run(&mut s, "page.relayout", curved(None));
    let d = doc(&s);
    assert_eq!(own(d, &wires), vec![[0.0, 0.0]; 4], "the page takes it");
    assert_eq!(drawn_as(d, &wires), [PathStyle::Curved; 4]);
}

/// The middle of a shape's box and its width and height.
fn frame(d: &Document, id: u32) -> (P, P) {
    let c = shape_corners(d, 1, id).unwrap();
    let (x, y) = (c.iter().map(|p| p.0), c.iter().map(|p| p.1));
    let (left, right) = (x.clone().fold(f64::INFINITY, f64::min), x.fold(f64::NEG_INFINITY, f64::max));
    let (low, high) = (y.clone().fold(f64::INFINITY, f64::min), y.fold(f64::NEG_INFINITY, f64::max));
    (((left + right) / 2.0, (low + high) / 2.0), (right - left, high - low))
}

#[test]
fn an_org_chart_laid_out_again_stands_at_the_places_of_its_rules_and_glues_its_connectors_at_the_sides() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let put = |s: &mut Session, master: &str, at: P| {
        id_of(&run(s, "shape.drop", json!({"master": format!("orgchart.{master}"), "page": 1, "x": at.0, "y": at.1})))
    };
    let boss = put(&mut s, "executive", (5.5, 6.0));
    let reports: Vec<u32> = (0..3)
        .map(|_| {
            let at = frame(doc(&s), boss).0;
            put(&mut s, "manager", at)
        })
        .collect();
    run(&mut s, "orgchart.layout", json!({"layout": "top_to_bottom", "spacing": 0.5}));
    let wires: Vec<u32> = doc(&s)
        .page(1)
        .unwrap()
        .connects
        .iter()
        .filter(|c| c.from_cell.as_deref() == Some("BeginX") && c.to_sheet == boss)
        .map(|c| c.from_sheet)
        .collect();
    let glue = |s: &Session| wires.iter().map(|&w| connector_info(doc(s), 1, w)).collect::<Vec<_>>();
    // The reports stand in one row, a space of 0.5 apart, the middle one under the executive and a space below it; the executive keeps its middle.
    let check = |s: &Session, when: &str| {
        let (at, size) = frame(doc(s), boss);
        for (i, &report) in (0..).zip(&reports) {
            let (middle, report_size) = frame(doc(s), report);
            let want = (at.0 + f64::from(i - 1) * (report_size.0 + 0.5), at.1 - (size.1 / 2.0 + 0.5 + report_size.1 / 2.0));
            assert!((middle.0 - want.0).abs() < 1.0e-9 && (middle.1 - want.1).abs() < 1.0e-9, "{when}: report {i} at {middle:?}, want {want:?}");
        }
        at
    };
    let middle = check(&s, "laid out");
    let made = glue(&s);
    assert_eq!(wires.len(), 3, "a connector to each report");
    run(&mut s, "connector.reconnect", json!({"id": wires[0], "end": "begin", "target": {"id": boss, "point": 2}}));
    assert_ne!(glue(&s), made, "the begin is on the executive's right side now");
    run(&mut s, "shape.move", json!({"ids": [reports[1]], "dx": 1.0, "dy": -0.5}));
    run(&mut s, "orgchart.relayout", json!({}));
    assert_eq!(check(&s, "laid out again"), middle, "the executive did not move");
    assert_eq!(glue(&s), made, "the chart's connectors are glued at the sides of the flow again");
    check_session(&s).unwrap();
}
