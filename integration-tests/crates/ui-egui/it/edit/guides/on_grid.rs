//! A guide that is placed or dragged snaps to the grid within the Grid strength, unless Alt is held; a guide point snaps on each axis by itself.
//! Lengths are paper inches, and the pointer is given to egui as a person's would be.

use diacraft_engine::draw::shape_frame;
use egui::{Modifiers, Pos2};
use serde_json::json;

use crate::edit::guides::guides::{add_guide, element_center, guides, near, page_id, press_and_drag};
use crate::edit::text::editing::{at, edit_window, hold};
use crate::support::{Rest, Window, button, move_to, run_command};

/// One screen pixel at 100% zoom and 100% display scaling, in paper inches: 96 points to a paper inch.
const PIXEL: f64 = 1.0 / 96.0;

/// A window at 100% in decimal inches, whose grid at that zoom has lines every 0.2 in.
fn decimal_window() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "page.units", json!({"units": "IN"}));
    w
}

/// A guide's `PinX` in drawing inches.
fn pin_x(w: &Window, id: u32) -> f64 {
    shape_frame(w.state().session().document().unwrap(), page_id(w), id).unwrap().pin_x
}

/// The page's guide points as `guide.list` gives them: x and y in paper inches.
fn points(w: &mut Window) -> Vec<(f64, f64)> {
    let page = page_id(w);
    let answer = w.state_mut().execute("guide.list", &json!({"page": page})).unwrap();
    answer["points"].as_array().unwrap().iter().map(|p| (p["x"].as_f64().unwrap(), p["y"].as_f64().unwrap())).collect()
}

/// Presses at `from`, drags to `to` in five steps with `modifiers` held from the press to the release, and lets go.
fn drag_screen_with(w: &mut Window, from: Pos2, to: Pos2, modifiers: Modifiers) {
    for _ in 0..3 {
        move_to(w, from);
    }
    hold(w, modifiers);
    button(w, from, true);
    for step in 1..=5 {
        move_to(w, from + (to - from) * (step as f32 / 5.0));
    }
    button(w, to, false);
    hold(w, Modifiers::NONE);
    w.rest();
}

#[test]
fn a_guide_out_of_the_left_ruler_stands_on_the_grid_line_it_is_let_go_beside() {
    let mut w = decimal_window();
    let left = element_center(&w, "canvas.ruler.left");
    let to = at(&w, 3.0 + 3.0 * PIXEL, 4.0);
    press_and_drag(&mut w, left, to);
    let preview = w.state().drag_preview().expect("a drag out of the ruler has a preview");
    assert!(near(preview.guide_at.unwrap(), 3.0, 1e-6), "the preview is already on the grid line: {preview:?}");
    button(&mut w, to, false);
    w.rest();
    let made = guides(&w);
    assert_eq!(made.len(), 1, "{made:?}");
    assert!(near(pin_x(&w, made[0].id), 3.0, 1e-6), "the guide's PinX is 3: {}", pin_x(&w, made[0].id));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn with_alt_held_a_guide_out_of_the_left_ruler_stands_where_it_is_let_go() {
    let mut w = decimal_window();
    let left = element_center(&w, "canvas.ruler.left");
    let to = at(&w, 3.0 + 3.0 * PIXEL, 4.0);
    drag_screen_with(&mut w, left, to, Modifiers::ALT);
    let made = guides(&w);
    assert_eq!(made.len(), 1, "{made:?}");
    assert!(near(pin_x(&w, made[0].id), 3.0 + 3.0 * PIXEL, 1e-6), "Alt turns snapping off: {}", pin_x(&w, made[0].id));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_guide_dragged_later_stands_on_the_grid_line_it_is_let_go_beside() {
    let mut w = decimal_window();
    let id = add_guide(&mut w, "vertical", 4.3);
    let from = at(&w, 4.3, 6.5);
    let to = at(&w, 3.0 + 3.0 * PIXEL, 6.5);
    press_and_drag(&mut w, from, to);
    let preview = w.state().drag_preview().expect("dragging a guide has a preview");
    assert!(near(preview.guide_at.unwrap(), 3.0, 1e-6), "the preview is on the grid line: {preview:?}");
    button(&mut w, to, false);
    w.rest();
    let moved = guides(&w);
    assert_eq!(moved.len(), 1, "{moved:?}");
    assert!(near(pin_x(&w, id), 3.0, 1e-6), "the guide's PinX is 3: {}", pin_x(&w, id));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_guide_point_out_of_the_corner_goes_to_the_crossing_of_two_grid_lines() {
    let mut w = decimal_window();
    let corner = element_center(&w, "canvas.ruler.corner");
    let to = at(&w, 3.0 + 3.0 * PIXEL, 5.0 - 3.0 * PIXEL);
    press_and_drag(&mut w, corner, to);
    let preview = w.state().drag_preview().expect("a drag out of the corner has a preview");
    let landed = preview.guide_point.expect("the point's preview");
    assert!(near(landed.0, 3.0, 1e-6) && near(landed.1, 5.0, 1e-6), "each axis is on its grid line: {preview:?}");
    button(&mut w, to, false);
    w.rest();
    let made = points(&mut w);
    assert_eq!(made.len(), 1, "{made:?}");
    assert!(near(made[0].0, 3.0, 1e-6) && near(made[0].1, 5.0, 1e-6), "the point is on the crossing: {made:?}");
    assert_eq!(w.state().ui_panics(), 0);
}
