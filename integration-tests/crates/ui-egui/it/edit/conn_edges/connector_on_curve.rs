//! A connector's end let go near a curved connector or line glues at the nearest place on the curve, at any zoom, and the engine keeps it there.

use diacraft_testkit::package::{cell, shape};
use egui::Pos2;
use kurbo::{CubicBez, ParamCurve, ParamCurveNearest, Point};
use serde_json::json;

use crate::edit::guides::guides::press_and_drag;
use crate::edit::text::editing::{at, edit_window_on};
use crate::files::fixture::{boxed, page_with, placed, write};
use crate::support::{Rest, TempDir, Window, button, run_command};

const MOVE: Row = ("MoveTo", &[("X", "0"), ("Y", "0")]);
const HALF: Row = ("ArcTo", &[("X", "0.5"), ("Y", "0"), ("A", "-0.25")]);
const QUARTER: Row = ("ArcTo", &[("X", "0.5"), ("Y", "0"), ("A", "-0.10355339059327373")]);
const LINE: Row = ("LineTo", &[("X", "0.5"), ("Y", "0")]);

const NURBS: Row =
    ("NURBSTo", &[("X", "0.5"), ("Y", "0"), ("A", "0"), ("B", "1"), ("C", "0"), ("D", "1"), ("E", "NURBS(1,3,0,0,0.25,1,0,1,0.75,1,0,1)")]);

type Row = (&'static str, &'static [(&'static str, &'static str)]);

fn open_path(rows: &[Row]) -> String {
    let body: String = rows
        .iter()
        .enumerate()
        .map(|(at, (kind, cells))| {
            let cells: String = cells.iter().map(|(name, value)| cell(name, value)).collect();
            format!(r#"<Row T="{kind}" IX="{}">{cells}</Row>"#, at + 1)
        })
        .collect();
    let flags = [cell("NoFill", "1"), cell("NoLine", "0"), cell("NoShow", "0")].concat();
    format!(r#"<Section N="Geometry" IX="0">{flags}{body}</Section>"#)
}

fn simple_shapes(width: f64, height: f64, rows: &[Row]) -> String {
    let target = shape(2, &[placed(5.15, 4.0, width, height), open_path(rows)].concat());
    [boxed(1, 4.75, 3.9, 0.2, 0.2), target].concat()
}

fn half_shapes() -> String {
    simple_shapes(0.5, 0.25, &[MOVE, HALF])
}

fn quarter_shapes() -> String {
    simple_shapes(0.5, 0.2, &[MOVE, QUARTER])
}

fn freehand_shapes() -> String {
    simple_shapes(0.5, 0.4, &[MOVE, NURBS])
}

fn straight_shapes() -> String {
    simple_shapes(0.5, 0.0, &[MOVE, LINE])
}

fn curved_connector_shapes() -> String {
    let ends = [cell("ObjType", "2"), cell("BeginX", "5.15"), cell("BeginY", "4"), cell("EndX", "5.65"), cell("EndY", "4")].concat();
    let connector = shape(3, &[placed(5.15, 4.0, 0.5, 0.25), ends, open_path(&[MOVE, HALF])].concat());
    [boxed(1, 4.75, 3.9, 0.2, 0.2), boxed(2, 5.85, 3.9, 0.2, 0.2), connector].concat()
}

fn routed_curve_shapes() -> String {
    let ends = [cell("ObjType", "2"), cell("BeginX", "5.15"), cell("BeginY", "4"), cell("EndX", "5.65"), cell("EndY", "4")].concat();
    let marker = r#"<Section N="User"><Row N="DiaCraftRoute"><Cell N="Value" V="1"/></Row></Section>"#;
    let connector = shape(2, &[placed(5.15, 4.0, 0.5, 0.4), ends, marker.to_owned(), open_path(&[MOVE, NURBS])].concat());
    [boxed(1, 4.75, 3.9, 0.2, 0.2), connector].concat()
}

fn crossing_window(style: u32) -> (Window, u32) {
    let mut session = diacraft_testkit::fixtures::blank_session();
    // The upright one first: of two under the pointer the one that lies on top takes the end.
    session.execute("connector.add", &json!({"from": {"x": 5.0, "y": 1.0}, "to": {"x": 5.0, "y": 7.0}})).expect("the upright connector is added");
    let level =
        session.execute("connector.add", &json!({"from": {"x": 2.0, "y": 4.0}, "to": {"x": 8.0, "y": 4.0}})).expect("the level connector is added");
    let target = u32::try_from(level.get("id").and_then(serde_json::Value::as_u64).expect("connector.add answers with its id")).expect("the id fits");
    // Long and with both ends free, they run straight in the Straight style alone.
    session.execute("connector.style", &json!({"ids": [1, target], "style": "straight"})).expect("both are straight");
    session.execute("connector.line_jumps", &json!({"code": 1, "style": style})).expect("the jump is written");
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    run_command(&mut w, "view.zoom", json!({"percent": 25}));
    w.rest();
    (w, target)
}

fn drag_to(shapes: &str, source_at: (f64, f64), pointer: (f64, f64), percent: u32) -> (Window, Pos2) {
    let dir = TempDir::new("curve-glue");
    let file = write(dir.path(), "curve-glue.vsdx", &page_with(shapes));
    let mut session = diacraft_engine::Session::new();
    session.execute("file.open", &json!({"path": file.to_str().unwrap()})).unwrap();
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    w.rest();
    let middle = ((source_at.0 + pointer.0) / 2.0, (source_at.1 + pointer.1) / 2.0);
    let anchor = at(&w, middle.0, middle.1);
    run_command(&mut w, "view.zoom", json!({"percent": percent, "x": anchor.x, "y": anchor.y}));
    w.rest();
    run_command(&mut w, "tool.connector", json!({}));
    w.rest();
    let from = at(&w, source_at.0, source_at.1);
    let to = at(&w, pointer.0, pointer.1);
    press_and_drag(&mut w, from, to);
    (w, to)
}

fn points_of(w: &Window, target: u32) -> Vec<(f64, f64)> {
    let doc = w.state().session().document().expect("the drawing is open");
    let page = doc.pages.get(0).expect("the first page").id;
    let per_inch = diacraft_engine::draw::units_per_inch(doc, page);
    diacraft_engine::draw::connection_points(doc, page, target).into_iter().map(|p| (p.x / per_inch, p.y / per_inch)).collect()
}

fn glue_on_curve(
    shapes: &str,
    target: u32,
    source_at: (f64, f64),
    on: (f64, f64),
    outward: (f64, f64),
    distance: impl Fn((f64, f64)) -> f64,
    percent: u32,
) -> ((f64, f64), (f64, f64)) {
    let scale = 96.0 * f64::from(percent) / 100.0;
    let offset = 0.4 * 5.0 / scale;
    let pointer = (on.0 + outward.0 * offset, on.1 + outward.1 * offset);
    let (mut w, to) = drag_to(shapes, source_at, pointer, percent);
    let preview = w.state().drag_preview().expect("the drag is on");
    let end = preview.end.expect("the end is shown");
    assert_eq!(preview.end_on, Some(target), "at {percent}% the pointer is on the curve");
    assert_eq!(preview.end_glued, None, "at {percent}% a new point is made on the curve");
    let off = distance(end) * scale;
    assert!(off < 0.01, "at {percent}% the end is {off} points from the curve: {end:?}");
    button(&mut w, to, false);
    w.rest();
    let held = points_of(&w, target);
    assert_eq!(held.len(), 1, "at {percent}% one connection point was added: {held:?}");
    let glued = held.first().copied().unwrap_or((f64::NAN, f64::NAN));
    let glued_off = distance(glued) * scale;
    assert!(glued_off < 0.01, "at {percent}% the glued end is {glued_off} points from the curve: {glued:?}");
    let moved = (glued.0 - end.0).hypot(glued.1 - end.1) * scale;
    assert!(moved < 0.01, "at {percent}% the glued end stands {moved} points from the place found: {glued:?} against {end:?}");
    assert_eq!(w.state().ui_panics(), 0);
    (end, glued)
}

fn arc_distance(centre: (f64, f64), radius: f64) -> impl Fn((f64, f64)) -> f64 {
    move |p: (f64, f64)| ((p.0 - centre.0).hypot(p.1 - centre.1) - radius).abs()
}

fn freehand_at(t: f64) -> (f64, f64) {
    let cubic = CubicBez::new((5.15, 4.0), (5.275, 4.4), (5.525, 4.4), (5.65, 4.0));
    let point = cubic.eval(t);
    (point.x, point.y)
}

fn freehand_distance(p: (f64, f64)) -> f64 {
    let cubic = CubicBez::new((5.15, 4.0), (5.275, 4.4), (5.525, 4.4), (5.65, 4.0));
    cubic.nearest(Point::new(p.0, p.1), 1.0e-9).distance_sq.sqrt()
}

#[test]
fn a_half_circle_arc_glues_at_the_nearest_place_on_the_curve_at_25_and_800_percent() {
    let shapes = half_shapes();
    let distance = arc_distance((5.4, 4.0), 0.25);
    for percent in [25_u32, 800] {
        glue_on_curve(&shapes, 2, (4.85, 4.0), (5.4, 4.25), (0.0, 1.0), &distance, percent);
    }
}

#[test]
fn a_quarter_arc_glues_at_the_nearest_place_on_the_curve_at_25_and_800_percent() {
    let shapes = quarter_shapes();
    let radius = 0.5 / std::f64::consts::SQRT_2;
    let distance = arc_distance((5.4, 3.75), radius);
    let on = (5.4, 3.75 + radius);
    for percent in [25_u32, 800] {
        glue_on_curve(&shapes, 2, (4.85, 4.0), on, (0.0, 1.0), &distance, percent);
    }
}

#[test]
fn a_curved_connector_between_two_shapes_glues_at_the_nearest_place_on_its_curve_at_25_and_800_percent() {
    let shapes = curved_connector_shapes();
    let distance = arc_distance((5.4, 4.0), 0.25);
    for percent in [25_u32, 800] {
        glue_on_curve(&shapes, 3, (4.85, 4.0), (5.4, 4.25), (0.0, 1.0), &distance, percent);
    }
}

#[test]
fn a_freehand_curve_glues_at_the_nearest_place_on_its_curve_at_25_and_800_percent() {
    let shapes = freehand_shapes();
    let on = freehand_at(7.0 / 16.0);
    for percent in [25_u32, 800] {
        glue_on_curve(&shapes, 2, (4.85, 4.0), on, (0.0, 1.0), freehand_distance, percent);
    }
}

#[test]
fn a_straight_connector_glues_at_the_same_place_as_before_at_25_and_800_percent() {
    let shapes = straight_shapes();
    let distance = |p: (f64, f64)| ((p.0 - 5.4).powi(2) + (p.1 - 4.0).powi(2)).sqrt();
    for percent in [25_u32, 800] {
        let (end, glued) = glue_on_curve(&shapes, 2, (4.85, 4.0), (5.4, 4.0), (0.0, 1.0), distance, percent);
        assert!((end.0 - 5.4).abs() < 1.0e-5 && (end.1 - 4.0).abs() < 1.0e-5, "at {percent}% the end is {end:?}");
        assert!((glued.0 - 5.4).abs() < 1.0e-5 && (glued.1 - 4.0).abs() < 1.0e-5, "at {percent}% the glued end is {glued:?}");
    }
}

#[test]
fn a_pointer_beyond_the_reach_of_a_curve_gives_no_glue_at_25_and_800_percent() {
    let shapes = half_shapes();
    for percent in [25_u32, 800] {
        let scale = 96.0 * f64::from(percent) / 100.0;
        let pointer = (5.4, 4.25 + 7.0 / scale);
        let (mut w, to) = drag_to(&shapes, (4.85, 4.0), pointer, percent);
        let preview = w.state().drag_preview().expect("the drag is on");
        assert_eq!(preview.end_on, None, "at {percent}% a pointer past the reach has no path to glue to: {:?}", preview.end);
        assert_eq!(preview.end_glued, None, "at {percent}% a pointer past the reach is glued to nothing");
        button(&mut w, to, false);
        w.rest();
        let held = points_of(&w, 2);
        assert!(held.is_empty(), "at {percent}% no connection point was added to the curve: {held:?}");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

fn check_jump_look(style: u32, look: &str) {
    let half = 0.125 * 2.0 / 3.0 / 2.0;
    let scale = 96.0 * 0.25;
    for (where_at, beside) in [("on top", 0.0_f64), ("beside", 0.6 * half)] {
        let pointer = (5.0 + beside, 4.0 + half);
        let (mut w, target) = crossing_window(style);
        run_command(&mut w, "tool.connector", json!({}));
        w.rest();
        let from = at(&w, 3.0, 5.0);
        let to = at(&w, pointer.0, pointer.1);
        press_and_drag(&mut w, from, to);
        let preview = w.state().drag_preview().expect("the drag is on");
        let end = preview.end.expect("the end is shown");
        assert_eq!(preview.end_on, Some(target), "{look} {where_at} at {pointer:?}: the mark is on the connector");
        assert_eq!(preview.end_glued, None, "{look} {where_at} at {pointer:?}: a point will be added");
        let off = ((end.0 - pointer.0).powi(2) + (end.1 - 4.0).powi(2)).sqrt() * scale;
        assert!(off < 0.01, "{look} {where_at} at {pointer:?}: the window's mark is {off} points off the leg: {end:?}");
        button(&mut w, to, false);
        w.rest();
        let held = points_of(&w, target);
        assert_eq!(held.len(), 1, "{look} {where_at} at {pointer:?}: one point was added: {held:?}");
        let glued = held.first().copied().unwrap_or((f64::NAN, f64::NAN));
        let off = ((glued.0 - pointer.0).powi(2) + (glued.1 - 4.0).powi(2)).sqrt() * scale;
        assert!(off < 0.01, "{look} {where_at} at {pointer:?}: the glued end is {off} points off the leg: {glued:?}");
        let moved = (glued.0 - end.0).hypot(glued.1 - end.1) * scale;
        assert!(moved < 0.01, "{look} {where_at} at {pointer:?}: the end moved {moved} points on the drop");
        run_command(&mut w, "connector.line_jumps", json!({"code": 0}));
        let after = points_of(&w, target);
        assert_eq!(after.len(), 1, "{look} {where_at} at {pointer:?}: the point stays after the jump goes: {after:?}");
        assert!(
            after.first().is_some_and(|p| (p.0 - glued.0).abs() < 1.0e-9 && (p.1 - glued.1).abs() < 1.0e-9),
            "{look} {where_at} at {pointer:?}: taking the jump away moves the end from {glued:?} to {after:?}"
        );
        assert_eq!(w.state().ui_panics(), 0);
    }
}

#[test]
fn an_end_on_an_arc_jump_glues_on_the_leg_in_the_window_and_the_engine() {
    check_jump_look(1, "arc");
}

#[test]
fn an_end_on_a_gap_jump_glues_on_the_leg_in_the_window_and_the_engine() {
    check_jump_look(2, "gap");
}

#[test]
fn an_end_on_a_square_jump_glues_on_the_leg_in_the_window_and_the_engine() {
    check_jump_look(3, "square");
}

#[test]
fn a_routed_curved_connector_still_glues_at_the_nearest_place_on_its_curve() {
    let shapes = routed_curve_shapes();
    let on = freehand_at(7.0 / 16.0);
    for percent in [25_u32, 800] {
        glue_on_curve(&shapes, 2, (4.85, 4.0), on, (0.0, 1.0), freehand_distance, percent);
    }
}
