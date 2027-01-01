//! A connector of a draw.io file keeps draw.io's route when the file is opened and saved, and a moved shape or a reset routes it as DiaCraft does.
//! The drawings are those of the reader's table of routes.

use diacraft_doc::Document;
use diacraft_testkit::mxfile::{mxfile, plain_page};
use diacraft_testkit_base::tsv::Row;
use serde_json::json;

use crate::io::formats::drawiofile::drawio_edge_glue::{drawn, near, opened};
use crate::io::formats::drawiofile::drawio_save_shapes::{reopen, save};
use crate::run;

const TABLE: &str = include_str!("../../../../../../mxfile/it/model/connector_ends/drawn_routes.tsv");

/// How far, in px, a point of a route may be from where it was.
const NEAR: f64 = 0.5;

/// The drawings of the table whose route a save does not keep, since it writes a connector of another program's file by M-OUT-EDGE, which says its route in draw.io's own terms:
///
/// * 0067 0303 0314 0362 have a jog of under half a px that goes;
/// * 0085 0086 0247 0289 0324 0332 0333 0350 have one straight leg that is written with a fixed end and no waypoint, so that draw.io routes round (0262 gains a jog the same way);
/// * 0070 0097 0102 0103 0118 0125 0126 0138 0139 go out and back along one line, which waypoints do not keep;
/// * 0290 has no length and shows no line, and is written as a connector that shows one.
const NOT_KEPT: [&str; 23] = [
    "0067", "0070", "0085", "0086", "0097", "0102", "0103", "0118", "0125", "0126", "0138", "0139", "0247", "0262", "0289", "0290", "0303", "0314",
    "0324", "0332", "0333", "0350", "0362",
];

/// draw.io's route of [`jetty_cells`].
const JETTY_ROUTE: [(f64, f64); 4] = [(200.0, 130.0), (470.0, 130.0), (470.0, 330.0), (400.0, 330.0)];

fn pair(text: &str, sep: char) -> (f64, f64) {
    let (x, y) = text.split_once(sep).expect("two numbers");
    (x.parse().expect("a number"), y.parse().expect("a number"))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")
}

/// The vertex `id` of a row's `x y w h|style`.
fn vertex(id: &str, shape: &str) -> String {
    let (geometry, style) = shape.split_once('|').expect("a geometry and a style");
    let n: Vec<&str> = geometry.split(' ').collect();
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"{}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" as=\"geometry\"/></mxCell>",
        escape(style),
        n[0],
        n[1],
        n[2],
        n[3]
    )
}

/// The file of one row of the table: its shapes, and its connector with its free points and waypoints.
fn file(row: &Row) -> String {
    let mut cells = String::new();
    let mut inside = String::new();
    if !row.get("way").is_empty() {
        let points: String = row.get("way").split(';').map(|p| pair(p, ' ')).map(|(x, y)| format!("<mxPoint x=\"{x}\" y=\"{y}\"/>")).collect();
        inside = format!("<Array as=\"points\">{points}</Array>");
    }
    let mut ends = String::new();
    for (shape, free, point, end, id) in [("source", "from", "sourcePoint", "source", "s"), ("target", "to", "targetPoint", "target", "t")] {
        let named = if row.get(shape) == "=" { "s" } else { id };
        if !row.get(shape).is_empty() {
            if row.get(shape) != "=" {
                cells.push_str(&vertex(id, row.get(shape)));
            }
            ends.push_str(&format!(" {end}=\"{named}\""));
        }
        if !row.get(free).is_empty() {
            let (x, y) = pair(row.get(free), ' ');
            inside.push_str(&format!("<mxPoint x=\"{x}\" y=\"{y}\" as=\"{point}\"/>"));
        }
    }
    cells.push_str(&format!(
        "<mxCell id=\"e\" value=\"\" style=\"{}\" edge=\"1\" parent=\"1\"{ends}><mxGeometry relative=\"1\" as=\"geometry\">{inside}</mxGeometry></mxCell>",
        escape(row.get("style"))
    ));
    mxfile(&[plain_page("Page-1", &cells)])
}

/// The route of the drawing's one connector in page px, without the points that do nothing.
fn route(doc: &Document) -> Vec<(f64, f64)> {
    let page = doc.first_foreground_page().expect("a page");
    let connector = page.shapes.iter().find(|s| s.sheet.cells.contains_key("BeginX")).expect("a connector");
    simplified(drawn(doc, connector.id))
}

/// `points` without those that do nothing: a point at the place of the one before, and one on a straight leg.
fn simplified(mut points: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    points.dedup_by(|a, b| (a.0 - b.0).hypot(a.1 - b.1) <= 0.05);
    let mut i = 1;
    while i + 1 < points.len() {
        let (a, b, c) = (points[i - 1], points[i], points[i + 1]);
        let (u, v) = ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1));
        if (u.0 * v.1 - u.1 * v.0).abs() / u.0.hypot(u.1).max(1e-9) <= 0.05 && u.0 * v.0 + u.1 * v.1 >= 0.0 {
            points.remove(i);
        } else {
            i += 1;
        }
    }
    points
}

fn same(a: &[(f64, f64)], b: &[(f64, f64)]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a.0 - b.0).hypot(a.1 - b.1) <= NEAR)
}

#[test]
fn opening_keeps_the_route_the_reader_gives_and_a_save_keeps_its_points() {
    let (mut rerouted, mut moved, mut cut) = (Vec::new(), Vec::new(), Vec::new());
    for row in diacraft_testkit_base::tsv::rows(TABLE) {
        let xml = file(&row);
        let read = diacraft_mxfile::read(xml.as_bytes(), &diacraft_mxfile::Limits::default()).expect("the drawing opens");
        let finished = reopen(&xml);
        let (saved, outcome) = save(&finished);
        let case = row.get("case");
        if !same(&route(&read.doc), &route(&finished)) {
            rerouted.push(case.to_owned());
        }
        if !same(&route(&finished), &route(&reopen(&saved))) {
            moved.push(case.to_owned());
        }
        if outcome.written.notes.iter().any(|n| n.class == "drawio_write_route_cut") {
            cut.push(case.to_owned());
        }
    }
    assert!(rerouted.is_empty(), "opening routes {} connectors again: {}", rerouted.len(), rerouted.join(" "));
    assert_eq!(moved, NOT_KEPT, "a save moves the route of other connectors than the ones listed");
    assert!(cut.is_empty(), "a save cuts the route of {} connectors: {}", cut.len(), cut.join(" "));
}

#[test]
fn a_save_keeps_the_perimeter_and_the_spacing_that_place_an_end() {
    // A round shape that ends on its box and a bar that ends in line have to say so again; a box and an `ellipse` have nothing to say.
    let cells = [
        vertex("s", "100 100 40 40|shape=ellipse;html=1;"),
        vertex("t", "300 100 10 200|perimeter=orthogonalPerimeter;html=1;"),
        vertex("box", "100 400 40 40|html=1;"),
        vertex("oval", "200 400 40 40|ellipse;html=1;"),
        "<mxCell id=\"e\" value=\"\" style=\"endArrow=block;sourcePerimeterSpacing=6;\" edge=\"1\" parent=\"1\" source=\"s\" target=\"t\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>".to_owned(),
    ];
    let opened = reopen(&mxfile(&[plain_page("Page-1", &cells.concat())]));
    let (saved, _) = save(&opened);
    for key in ["perimeter=orthogonalPerimeter;", "perimeter=rectanglePerimeter;", "sourcePerimeterSpacing=6;"] {
        assert!(saved.contains(key), "{key} is not in {saved}");
    }
    assert_eq!(saved.matches("perimeter=").count(), 2, "{saved}");
    let reopened = reopen(&saved);
    assert!(same(&route(&opened), &route(&reopened)), "the ends stay: {:?} and {:?}", route(&opened), route(&reopened));
}

/// Two boxes and a connector from the right of one to the right of the other with `jettySize=70`, a key that DiaCraft's router does not know: ids 1, 2 and 3.
fn jetty_cells() -> String {
    let boxed = |id: &str, x: f64, y: f64| vertex(id, &format!("{x} {y} 100 60|"));
    let style = "edgeStyle=orthogonalEdgeStyle;exitX=1;exitY=0.5;entryX=1;entryY=0.5;jettySize=70;";
    format!(
        "{}{}<mxCell id=\"e\" value=\"\" style=\"{style}\" edge=\"1\" parent=\"1\" source=\"a\" target=\"b\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>",
        boxed("a", 100.0, 100.0),
        boxed("b", 300.0, 300.0)
    )
}

/// Whether every leg of `points` is level or upright.
fn square(points: &[(f64, f64)]) -> bool {
    points.windows(2).all(|w| (w[0].0 - w[1].0).abs() <= NEAR || (w[0].1 - w[1].1).abs() <= NEAR)
}

#[test]
fn a_moved_shape_routes_the_connector_as_diacraft_does() {
    let (mut s, _dir) = opened(&jetty_cells());
    let route_now = |s: &diacraft_engine::Session| route(s.document().expect("a drawing"));
    assert!(same(&route_now(&s), &JETTY_ROUTE), "as opened: {:?}", route_now(&s));
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 1.0, "dy": 0.0}));
    let moved = route_now(&s);
    assert!(square(&moved), "level and upright legs: {moved:?}");
    near(*moved.last().expect("an end"), (500.0, 330.0), NEAR, "the end follows its shape");
    assert!(moved.iter().all(|p| (p.0 - 570.0).abs() > NEAR), "the jetty of the file is no more: {moved:?}");
    run(&mut s, "edit.undo", json!({}));
    assert!(same(&route_now(&s), &JETTY_ROUTE), "undo gives the file's route back: {:?}", route_now(&s));
}

#[test]
fn a_reset_routes_the_connector_as_diacraft_does() {
    let (mut s, _dir) = opened(&jetty_cells());
    let route_now = |s: &diacraft_engine::Session| route(s.document().expect("a drawing"));
    run(&mut s, "connector.reset", json!({"ids": [3]}));
    let reset = route_now(&s);
    assert!(square(&reset), "level and upright legs: {reset:?}");
    assert!(!same(&reset, &JETTY_ROUTE), "DiaCraft's own route: {reset:?}");
}

#[test]
fn a_connector_of_a_group_between_two_shapes_in_line_is_straight() {
    let group = "<mxCell id=\"g\" value=\"\" style=\"group\" vertex=\"1\" connectable=\"0\" parent=\"1\"><mxGeometry x=\"100\" y=\"100\" width=\"300\" height=\"60\" as=\"geometry\"/></mxCell>";
    let member = |id: &str, x: f64| vertex(id, &format!("{x} 0 100 60|")).replace("parent=\"1\"", "parent=\"g\"");
    let line = "<mxCell id=\"e\" value=\"\" style=\"edgeStyle=orthogonalEdgeStyle;\" edge=\"1\" parent=\"g\" source=\"a\" target=\"b\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>";
    let (s, _dir) = opened(&format!("{group}{}{}{line}", member("a", 0.0), member("b", 200.0)));
    let doc = s.document().expect("a drawing");
    let page = doc.first_foreground_page().expect("a page");
    let group = page.shapes.iter().find(|s| s.has_members()).expect("the group");
    let connector = group.children.iter().find(|s| s.sheet.cells.contains_key("BeginX")).expect("its connector");
    let points = simplified(drawn(doc, connector.id));
    assert!(points.len() == 2 && (points[0].1 - points[1].1).abs() <= NEAR, "one level leg: {points:?}");
}
