//! A curved connector's highlight is drawn along the curves the page draws, flattened to a quarter of a point at the zoom of the view and cut to the view.

use diacraft_testkit::package::{cell, shape};
use diacraft_ui_egui::theme::{Tokens, select};
use egui::epaint::ColorMode;
use egui::{Color32, Pos2, Shape};
use kurbo::{CubicBez, ParamCurve};
use serde_json::json;

use crate::edit::scene::curved_shapes::{MOVE, Row, path};
use crate::edit::select_look::selection_look::painted;
use crate::edit::text::editing::{at, edit_window_on};
use crate::files::fixture::{boxed, page_with, placed, write};
use crate::support::{Rest, TempDir, Window, run_command};

const HALF: HighlightRow = ("ArcTo", &[("X", "0.5"), ("Y", "0"), ("A", "-0.25")]);
const QUARTER: HighlightRow = ("ArcTo", &[("X", "0.5"), ("Y", "0"), ("A", "-0.10355339059327373")]);
const LINE: HighlightRow = ("LineTo", &[("X", "0.5"), ("Y", "0")]);

const NURBS: HighlightRow =
    ("NURBSTo", &[("X", "0.5"), ("Y", "0"), ("A", "0"), ("B", "1"), ("C", "0"), ("D", "1"), ("E", "NURBS(1,3,0,0,0.25,1,0,1,0.75,1,0,1)")]);

type HighlightRow = Row<'static>;

fn connector(id: u32, x: f64, y: f64, width: f64, height: f64, rows: &[Row<'_>]) -> String {
    let ends = [
        cell("ObjType", "2"),
        cell("BeginX", &x.to_string()),
        cell("BeginY", &y.to_string()),
        cell("EndX", &(x + width).to_string()),
        cell("EndY", &y.to_string()),
    ]
    .concat();
    shape(id, &[placed(x, y, width, height), ends, path(false, rows)].concat())
}

fn window_on(dir: &TempDir, shapes: &str) -> Window {
    let file = write(dir.path(), "curved.vsdx", &page_with(shapes));
    let mut session = diacraft_engine::Session::new();
    session.execute("file.open", &json!({"path": file.to_str().unwrap()})).unwrap();
    edit_window_on(session, [1280.0, 900.0])
}

fn zoom_about(w: &mut Window, percent: u32, about: (f64, f64)) {
    let anchor = at(w, about.0, about.1);
    run_command(w, "view.zoom", json!({"percent": percent, "x": anchor.x, "y": anchor.y}));
    w.rest();
}

fn frame_paths(w: &Window) -> Vec<Vec<Pos2>> {
    let t = Tokens::light();
    painted(w)
        .into_iter()
        .filter_map(|s| match s {
            Shape::Path(p) if !p.closed => {
                let colour = match p.stroke.color {
                    ColorMode::Solid(c) => c,
                    ColorMode::UV(_) => Color32::TRANSPARENT,
                };
                let width = p.stroke.width;
                let framed = (width - select::FRAME).abs() < 1.0e-3 || (width - select::FRAME_PRIMARY).abs() < 1.0e-3;
                (colour == t.select_frame && framed).then_some(p.points)
            }
            _ => None,
        })
        .collect()
}

fn segment_distance(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let length = ab.length_sq();
    if length <= f32::MIN_POSITIVE || !length.is_finite() {
        return a.distance(p);
    }
    let t = ((p - a).dot(ab) / length).clamp(0.0, 1.0);
    (a + ab * t).distance(p)
}

fn polyline_distance(points: &[Pos2], p: Pos2) -> f32 {
    points
        .windows(2)
        .filter_map(|w| match (w.first(), w.get(1)) {
            (Some(a), Some(b)) => Some(segment_distance(p, *a, *b)),
            _ => None,
        })
        .fold(f32::INFINITY, f32::min)
}

fn assert_highlight_reaches(w: &Window, point: (f64, f64), limit: f32, label: &str) {
    let on = at(w, point.0, point.1);
    let paths = frame_paths(w);
    assert!(!paths.is_empty(), "{label}: the connector has no frame");
    let near = paths.iter().map(|path| polyline_distance(path, on)).fold(f32::INFINITY, f32::min);
    assert!(near < limit, "{label}: the frame is {near} points from the curve at {point:?}");
}

fn freehand_at(t: f64) -> (f64, f64) {
    let cubic = CubicBez::new((5.15, 4.0), (5.275, 4.4), (5.525, 4.4), (5.65, 4.0));
    let point = cubic.eval(t);
    (point.x, point.y)
}

#[test]
fn a_half_circle_connectors_highlight_follows_its_curve_at_25_and_800_percent() {
    let shapes = [boxed(1, 4.75, 3.9, 0.2, 0.2), connector(2, 5.15, 4.0, 0.5, 0.25, &[MOVE, HALF])].concat();
    let dir = TempDir::new("highlight-half");
    let mut w = window_on(&dir, &shapes);
    for percent in [25_u32, 800] {
        zoom_about(&mut w, percent, (5.4, 4.25));
        run_command(&mut w, "edit.select", json!({"ids": [1, 2]}));
        w.rest();
        assert_highlight_reaches(&w, (5.4, 4.25), 0.5, &format!("{percent}%"));
        assert_eq!(w.state().selection(), [1, 2]);
        assert_eq!(w.state().ui_panics(), 0);
    }
}

#[test]
fn a_quarter_arc_connectors_highlight_follows_its_curve_at_25_and_800_percent() {
    let shapes = [boxed(1, 4.75, 3.9, 0.2, 0.2), connector(2, 5.15, 4.0, 0.5, 0.2, &[MOVE, QUARTER])].concat();
    let dir = TempDir::new("highlight-quarter");
    let mut w = window_on(&dir, &shapes);
    let apex = (5.4, 3.75 + 0.5 / std::f64::consts::SQRT_2);
    for percent in [25_u32, 800] {
        zoom_about(&mut w, percent, apex);
        run_command(&mut w, "edit.select", json!({"ids": [1, 2]}));
        w.rest();
        assert_highlight_reaches(&w, apex, 0.5, &format!("{percent}%"));
        assert_eq!(w.state().selection(), [1, 2]);
        assert_eq!(w.state().ui_panics(), 0);
    }
}

#[test]
fn a_curved_connector_between_two_shapes_highlights_along_its_curve_at_25_and_800_percent() {
    let shapes = [boxed(1, 4.75, 3.9, 0.2, 0.2), boxed(2, 5.85, 3.9, 0.2, 0.2), connector(3, 5.15, 4.0, 0.5, 0.25, &[MOVE, HALF])].concat();
    let dir = TempDir::new("highlight-between");
    let mut w = window_on(&dir, &shapes);
    for percent in [25_u32, 800] {
        zoom_about(&mut w, percent, (5.4, 4.25));
        run_command(&mut w, "edit.select", json!({"ids": [2, 3]}));
        w.rest();
        assert_highlight_reaches(&w, (5.4, 4.25), 0.5, &format!("{percent}%"));
        assert_eq!(w.state().selection(), [2, 3]);
        assert_eq!(w.state().ui_panics(), 0);
    }
}

#[test]
fn a_freehand_connectors_highlight_follows_its_curve_at_25_and_800_percent() {
    let shapes = [boxed(1, 4.75, 3.9, 0.2, 0.2), connector(2, 5.15, 4.0, 0.5, 0.4, &[MOVE, NURBS])].concat();
    let dir = TempDir::new("highlight-freehand");
    let mut w = window_on(&dir, &shapes);
    let on = freehand_at(7.0 / 16.0);
    for percent in [25_u32, 800] {
        zoom_about(&mut w, percent, on);
        run_command(&mut w, "edit.select", json!({"ids": [1, 2]}));
        w.rest();
        assert_highlight_reaches(&w, on, 0.35, &format!("{percent}%"));
        assert_eq!(w.state().selection(), [1, 2]);
        assert_eq!(w.state().ui_panics(), 0);
    }
}

#[test]
fn a_straight_connectors_highlight_keeps_its_two_end_points() {
    let shapes = [boxed(1, 4.75, 3.9, 0.2, 0.2), connector(2, 5.15, 4.0, 0.5, 0.0, &[MOVE, LINE])].concat();
    let dir = TempDir::new("highlight-straight");
    let mut w = window_on(&dir, &shapes);
    run_command(&mut w, "edit.select", json!({"ids": [1, 2]}));
    w.rest();
    let paths = frame_paths(&w);
    assert_eq!(paths.len(), 1, "the straight connector paints one frame path: {paths:?}");
    let points = paths.first().expect("one frame path");
    assert_eq!(points.len(), 2, "the straight connector keeps its two end points: {points:?}");
    let start = at(&w, 5.15, 4.0);
    let end = at(&w, 5.65, 4.0);
    assert!(points.first().is_some_and(|p| p.distance(start) < 1.0e-3), "first point: {points:?}");
    assert!(points.last().is_some_and(|p| p.distance(end) < 1.0e-3), "last point: {points:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_curved_connector_off_the_view_paints_no_frame_path() {
    let shapes = [boxed(1, 4.75, 3.9, 0.2, 0.2), connector(2, 5.15, 50.0, 0.5, 0.25, &[MOVE, HALF])].concat();
    let dir = TempDir::new("highlight-offscreen");
    let mut w = window_on(&dir, &shapes);
    run_command(&mut w, "edit.select", json!({"ids": [1, 2]}));
    w.rest();
    let paths = frame_paths(&w);
    assert!(paths.is_empty(), "a curved connector out of the view paints no frame path: {paths:?}");
    assert_eq!(w.state().ui_panics(), 0);
}
