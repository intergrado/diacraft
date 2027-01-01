//! The end of a line goes onto another line and onto a connector while Shape geometry is ticked under Snap to, and with that box clear under Glue to it is glued to nothing.
//! The end of a connector, the other drawing tools and a shape that is dragged are not pulled to a line then. What
//! is glued there is in `glued_to_a_line.rs`.

use diacraft_engine::snap::OPTIONS;
use egui::{Modifiers, vec2};
use serde_json::{Map, Value, json};

use crate::edit::guides::guides::{bounds, press_and_drag};
use crate::edit::text::editing::{at, drag_with, edit_window, shape_ids};
use crate::support::{Rest, Window, button, run_command};

pub(super) type P = (f64, f64);

/// A window on an empty page at 100 %, a screen point to a pixel, with Snap and Glue on and of the boxes under them those in `on` alone.
pub(super) fn window(on: &[&str]) -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    only(&mut w, on);
    w
}

fn only(w: &mut Window, on: &[&str]) {
    let options: Map<String, Value> =
        OPTIONS.iter().map(|o| (o.name.to_owned(), json!(matches!(o.name, "snap" | "glue") || on.contains(&o.name)))).collect();
    run_command(w, "snap.set", Value::Object(options));
    w.rest();
}

/// Runs `command` on the first page. → the `ID` of the shape it made.
pub(super) fn made(w: &mut Window, command: &str, mut params: Value) -> u32 {
    params["page"] = json!(w.state().session().document().unwrap().pages.get(0).unwrap().id);
    let answer = w.state_mut().execute(command, &params).unwrap();
    w.rest();
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// A drawn line and a straight connector, each from (2, 5) to (7, 5) inches.
pub(super) fn targets(w: &mut Window, connector: bool) -> u32 {
    if connector {
        let id = made(w, "connector.add", json!({"from": {"x": 2.0, "y": 5.0}, "to": {"x": 7.0, "y": 5.0}}));
        run_command(w, "connector.style", json!({"ids": [id], "style": "straight"}));
        id
    } else {
        made(w, "shape.draw", json!({"tool": "line", "points": [[2.0, 5.0], [7.0, 5.0]]}))
    }
}

pub(super) fn last_shape(w: &Window) -> u32 {
    *shape_ids(w).last().unwrap()
}

/// Where the end of the line `id` is, and how many ends and connection points glue has made on the page.
pub(super) fn end_of(w: &Window, id: u32) -> (P, usize) {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap();
    let end = w.state().page_point_at(w.state().connector_end_point(id, true).expect("an end handle")).unwrap();
    let points: usize = page.shapes.iter().map(|shape| diacraft_engine::draw::connection_points(doc, page.id, shape.id).len()).sum();
    (end, page.connects.len() + points)
}

/// Drags `tool` from (4, 2.5) to `pixels` above the line at (5, 5), and lets go. → the tip the drag showed there.
fn draw_to(w: &mut Window, tool: &str, pixels: f32) -> Value {
    run_command(w, tool, json!({}));
    w.rest();
    let (from, on) = (at(w, 4.0, 2.5), at(w, 5.0, 5.0));
    let to = on - vec2(0.0, pixels);
    press_and_drag(w, from, to);
    w.step();
    let tip = w.state().window_state()["snapTip"].clone();
    button(w, to, false);
    w.rest();
    tip
}

pub(super) fn select(w: &mut Window, id: u32) {
    run_command(w, "tool.pointer", json!({}));
    run_command(w, "edit.select", json!({"ids": [id]}));
    w.rest();
}

pub(super) fn is_near(a: P, b: P, within: f64) -> bool {
    (a.0 - b.0).abs() < within && (a.1 - b.1).abs() < within
}

#[test]
fn a_drawn_end_four_pixels_beside_a_line_or_a_connector_goes_onto_it_and_is_glued_to_nothing() {
    for connector in [false, true] {
        let mut w = window(&["snap_geometry"]);
        let target = targets(&mut w, connector);
        assert_eq!(draw_to(&mut w, "tool.line", 4.0), json!("Snap to Geometry"), "connector {connector}");
        let line = last_shape(&w);
        select(&mut w, line);
        let (end, glue) = end_of(&w, line);
        assert!(is_near(end, (5.0, 5.0), 0.011) && glue == 0, "connector {connector}: {end:?}, {glue}");
        // It stays there when the other line goes.
        run_command(&mut w, "shape.move", json!({"ids": [target], "dx": 0.0, "dy": -1.0}));
        w.rest();
        assert!(is_near(end_of(&w, line).0, end, 1.0e-3), "connector {connector}");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

#[test]
fn nine_pixels_away_and_with_shape_geometry_clear_the_end_stays_where_it_is_let_go() {
    for (on, pixels) in [(["snap_geometry"].as_slice(), 9.0), (&["snap_vertices", "snap_connection_points", "intersections"], 4.0)] {
        let mut w = window(on);
        targets(&mut w, false);
        // The Drawing aids pull toward the level and the upright through the start, which is an inch off here.
        assert_eq!(draw_to(&mut w, "tool.line", pixels), Value::Null, "{on:?}");
        let line = last_shape(&w);
        select(&mut w, line);
        let (end, let_go) = (end_of(&w, line).0, 5.0 + f64::from(pixels) / 96.0);
        assert!(is_near(end, (5.0, let_go), 0.011), "{on:?}: {end:?}");
    }
}

/// With Shape vertices ticked too the end goes onto the very end of the other line, and the tip says so; with that box clear it goes to the nearest place of the path.
#[test]
fn beside_the_end_of_a_line_the_drawn_end_goes_onto_that_end_while_shape_vertices_is_ticked() {
    for (on, tip, x) in
        [(["snap_geometry", "snap_vertices"].as_slice(), "Snap to Vertex", 7.0), (&["snap_geometry"], "Snap to Geometry", 7.0 - 5.0 / 96.0)]
    {
        let mut w = window(on);
        targets(&mut w, false);
        run_command(&mut w, "tool.line", json!({}));
        w.rest();
        let (from, to) = (at(&w, 4.0, 2.5), at(&w, 7.0, 5.0) - vec2(5.0, 5.0));
        press_and_drag(&mut w, from, to);
        w.step();
        assert_eq!(w.state().window_state()["snapTip"], json!(tip), "{on:?}");
        button(&mut w, to, false);
        w.rest();
        let line = last_shape(&w);
        select(&mut w, line);
        let (end, glue) = end_of(&w, line);
        assert!(is_near(end, (x, 5.0), 0.011) && glue == 0, "{on:?}: {end:?}");
    }
}

#[test]
fn no_other_tool_goes_onto_a_line() {
    for tool in ["tool.arc", "tool.rectangle", "tool.ellipse", "tool.connector"] {
        let mut w = window(&["snap_geometry"]);
        targets(&mut w, false);
        assert_eq!(draw_to(&mut w, tool, 4.0), Value::Null, "{tool}");
        let shape = last_shape(&w);
        select(&mut w, shape);
        let has_ends = w.state().connector_end_point(shape, true).is_some();
        let top = if has_ends { end_of(&w, shape).0.1 } else { bounds(&w, shape).3 };
        assert!((top - 5.0 - 4.0 / 96.0).abs() < 0.011, "{tool} is let go at {top}");
    }
}

#[test]
fn a_shape_that_is_dragged_passes_a_line() {
    let mut w = window(&["snap_geometry"]);
    targets(&mut w, false);
    let shape = made(&mut w, "shape.draw", json!({"tool": "rectangle", "points": [[3.0, 2.0], [4.0, 3.0]]}));
    select(&mut w, shape);
    drag_with(&mut w, (3.5, 2.5), (3.5, 4.5 + 4.0 / 96.0), Modifiers::NONE);
    let top = bounds(&w, shape).3;
    assert!((top - 5.0 - 4.0 / 96.0).abs() < 0.011, "let go at {top}");
}

/// The end of a line that is on the page goes onto the other line when it is dragged, and that of a connector does not. With Glue to Connection points ticked it is glued there, as before.
#[test]
fn the_dragged_end_of_a_line_goes_onto_a_line_and_that_of_a_connector_does_not() {
    for (connector, on, tip, lands, glue) in [
        (false, ["snap_geometry"].as_slice(), json!("Snap to Geometry"), 5.0, 0),
        (true, &["snap_geometry"], Value::Null, 5.0 + 4.0 / 96.0, 0),
        (false, &["snap_geometry", "glue_connection_points"], json!("Glue to Geometry"), 5.0, 2),
    ] {
        let mut w = window(on);
        targets(&mut w, false);
        let points = json!([[3.0, 2.0], [4.0, 3.0]]);
        let line = if connector {
            made(&mut w, "connector.add", json!({"from": {"x": 3.0, "y": 2.0}, "to": {"x": 4.0, "y": 3.0}}))
        } else {
            made(&mut w, "shape.draw", json!({"tool": "line", "points": points}))
        };
        select(&mut w, line);
        let from = w.state().connector_end_point(line, true).expect("an end handle");
        let to = at(&w, 5.0, 5.0) - vec2(0.0, 4.0);
        press_and_drag(&mut w, from, to);
        w.step();
        assert_eq!(w.state().window_state()["snapTip"], tip, "connector {connector}, {on:?}");
        button(&mut w, to, false);
        w.rest();
        let (end, made) = end_of(&w, line);
        assert!(is_near(end, (5.0, lands), 0.011) && made == glue, "connector {connector}, {on:?}: {end:?}, {made}");
    }
}

/// A stroke that goes on from the end of a line is not pulled back onto that line.
#[test]
fn a_line_that_is_drawn_on_is_no_target_of_its_own_end() {
    let mut w = window(&["snap_geometry"]);
    let line = targets(&mut w, false);
    run_command(&mut w, "tool.line", json!({}));
    run_command(&mut w, "edit.select", json!({"ids": [line]}));
    w.rest();
    // From the end at (7, 5) back above the line, 7 pixels over it: nothing takes the end, and the Drawing aids are off.
    run_command(&mut w, "window.drawingAids", json!({"on": false}));
    let (from, to) = (at(&w, 7.0, 5.0), at(&w, 4.0, 5.0) - vec2(0.0, 7.0));
    press_and_drag(&mut w, from, to);
    w.step();
    assert_eq!(w.state().window_state()["snapTip"], Value::Null);
    button(&mut w, to, false);
    w.rest();
    assert_eq!(shape_ids(&w), [line], "the stroke goes on from the line");
    let top = bounds(&w, line).3;
    assert!((top - 5.0 - 7.0 / 96.0).abs() < 0.011, "the path ends at {top}");
}
