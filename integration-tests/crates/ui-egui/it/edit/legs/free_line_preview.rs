//! The dashed line that goes with the pointer while a connector is drawn, or an end of one is dragged: between two free places it is the line that the release draws, and with an end on a shape the
//! straight one.

use diacraft_engine::draw::connector_path;
use diacraft_ui_egui::theme::Tokens;
use egui::{Pos2, Shape};
use serde_json::json;

use crate::edit::draw::lock_ghost::{press_and_move, release};
use crate::edit::text::editing::{at, edit_window, legacy_drop, shape_ids};
use crate::support::{Rest, Window, run_command};

/// The width of the pen of the dashed line.
const PEN: f32 = 1.75;

/// How far a dash may lie from the line that it is a part of, and a corner of the line from the nearest dash, on the screen.
const ON_LINE: f32 = 1.0;
const OF_CORNER: f32 = 8.0;

type P = (f64, f64);

/// The ends of the dashes that the last frame drew for the dragged line, in the color of a free end and in that of one that is held.
fn dashes(w: &Window) -> Vec<Pos2> {
    fn walk(shape: &Shape, colours: [egui::Color32; 2], out: &mut Vec<Pos2>) {
        match shape {
            Shape::LineSegment { points, stroke } if colours.contains(&stroke.color) && (stroke.width - PEN).abs() < 0.01 => out.extend(points),
            Shape::Vec(inner) => inner.iter().for_each(|shape| walk(shape, colours, out)),
            _ => {}
        }
    }
    let tokens = Tokens::get(&w.ctx);
    let colours = [tokens.edit_line, tokens.glue_on];
    let mut out = Vec::new();
    w.output().shapes.iter().for_each(|clipped| walk(&clipped.shape, colours, &mut out));
    out
}

/// How far `p` is from the leg from `a` to `b`.
fn from_leg(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let (along, off) = (b - a, p - a);
    let share = (off.dot(along) / along.length_sq().max(1.0e-6)).clamp(0.0, 1.0);
    (off - along * share).length()
}

/// Asserts that `dashes` lie along `path`, in inches on the page, and go through each of its corners.
#[track_caller]
fn assert_along(w: &Window, dashes: &[Pos2], path: &[P], what: &str) {
    let corners: Vec<Pos2> = path.iter().map(|p| at(w, p.0, p.1)).collect();
    assert!(!dashes.is_empty(), "{what}: no dashed line");
    for dash in dashes {
        let off = corners.windows(2).map(|leg| from_leg(*dash, leg[0], leg[1])).fold(f32::INFINITY, f32::min);
        assert!(off < ON_LINE, "{what}: a dash at {dash:?} is {off} off {corners:?}");
    }
    for corner in &corners {
        let near = dashes.iter().map(|dash| dash.distance(*corner)).fold(f32::INFINITY, f32::min);
        assert!(near < OF_CORNER, "{what}: no dash near the corner {corner:?}, the nearest is {near} away");
    }
}

fn route(w: &Window, id: u32) -> Vec<P> {
    let doc = w.state().session().document().unwrap();
    connector_path(doc, doc.pages.get(0).unwrap().id, id).unwrap().points
}

/// Draws a connector from `from` to `to` with the button held at the end → the dashes before the release, and the connector.
fn drawn(w: &mut Window, from: P, to: P) -> (Vec<Pos2>, u32) {
    run_command(w, "tool.connector", json!({}));
    let (from, to) = (at(w, from.0, from.1), at(w, to.0, to.1));
    press_and_move(w, from, to);
    let shown = dashes(w);
    release(w, to);
    (shown, *shape_ids(w).last().unwrap())
}

#[test]
fn a_connector_drawn_between_two_free_places_shows_the_line_that_the_release_draws() {
    let mut w = edit_window([1280.0, 900.0]);
    for (from, to, corners) in [
        ((2.0, 7.0), (5.0, 7.0), 4),
        ((2.0, 6.0), (2.5, 6.0), 2),
        ((6.0, 3.0), (6.0, 6.0), 4),
        ((2.0, 4.0), (5.0, 4.5), 3),
        ((2.0, 2.0), (4.0, 3.5), 3),
    ] {
        let (shown, line) = drawn(&mut w, from, to);
        let path = route(&w, line);
        assert_eq!(path.len(), corners, "from {from:?} to {to:?}: {path:?}");
        assert_along(&w, &shown, &path, &format!("from {from:?} to {to:?}"));
    }
}

#[test]
fn an_end_that_is_dragged_to_a_free_place_shows_the_line_that_the_release_draws() {
    let mut w = edit_window([1280.0, 900.0]);
    let (_, line) = drawn(&mut w, (2.0, 7.0), (5.0, 7.0));
    run_command(&mut w, "tool.pointer", json!({}));
    for to in [(6.0, 7.0), (5.0, 5.0), (4.0, 7.0)] {
        w.state_mut().select(&[line]);
        w.rest();
        let end = *route(&w, line).last().unwrap();
        let (from, place) = (at(&w, end.0, end.1), at(&w, to.0, to.1));
        press_and_move(&mut w, from, place);
        let shown = dashes(&w);
        release(&mut w, place);
        assert_along(&w, &shown, &route(&w, line), &format!("dragged to {to:?}"));
    }
}

#[test]
fn a_connector_drawn_from_a_shape_shows_a_straight_line() {
    let mut w = edit_window([1280.0, 900.0]);
    legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    run_command(&mut w, "tool.connector", json!({}));
    let (from, to) = (at(&w, 3.75, 6.0), at(&w, 6.0, 4.0));
    press_and_move(&mut w, from, to);
    assert_along(&w, &dashes(&w), &[(3.75, 6.0), (6.0, 4.0)], "from the right point of a rectangle");
    release(&mut w, to);
}

#[test]
fn a_connector_drawn_along_a_guide_shows_the_line_that_the_release_draws() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "snap.set", json!({"guides": true, "grid": false, "ruler": false, "dynamic_grid": false}));
    run_command(&mut w, "guide.add", json!({"page": 1, "orientation": "horizontal", "at": 6.0}));
    w.rest();
    let (shown, line) = drawn(&mut w, (2.0, 6.0), (5.0, 6.0));
    let path = route(&w, line);
    let doc = w.state().session().document().unwrap();
    let rows = &doc.pages.get(0).unwrap().connects;
    let is_held = |end: &str| rows.iter().any(|row| row.from_sheet == line && row.from_cell.as_deref().is_some_and(|cell| cell.starts_with(end)));
    assert!(is_held("Begin") && is_held("End"), "the guide holds both ends");
    assert_eq!(path.len(), 4, "the line steps: {path:?}");
    assert_along(&w, &shown, &path, "along a guide");
}
