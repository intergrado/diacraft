//! A US page at 100 %, Fine, 96 pixels an inch, Snap on with Ruler subdivisions alone. A guide let go at 4.028 in stands on
//! the ruler tick 4.03125 in; with Ruler subdivisions cleared or Alt held it stands at 4.028 in. A guide moved later goes by the same rule.

use diacraft_engine::draw::shape_frame;
use egui::{Modifiers, Pos2};
use serde_json::json;

use crate::edit::guides::guides::{add_guide, element_center, guides, near, page_id, press_and_drag};
use crate::edit::text::editing::{at, edit_window, hold};
use crate::support::{Rest, Window, button, move_to, run_command};

/// A window at 100 % on a US page whose ruler is Fine, with Grid cleared and Ruler subdivisions ticked.
fn ruler_window() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "snap.set", json!({"grid": false, "ruler": true}));
    w
}

/// A guide's `PinX` in drawing inches.
fn pin_x(w: &Window, id: u32) -> f64 {
    shape_frame(w.state().session().document().unwrap(), page_id(w), id).unwrap().pin_x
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
fn a_guide_out_of_the_left_ruler_stands_on_the_ruler_tick_it_is_let_go_beside() {
    let mut w = ruler_window();
    let left = element_center(&w, "canvas.ruler.left");
    let to = at(&w, 4.028, 4.0);
    press_and_drag(&mut w, left, to);
    let preview = w.state().drag_preview().expect("a drag out of the ruler has a preview");
    assert!(near(preview.guide_at.unwrap(), 4.03125, 1e-6), "the preview is on the ruler tick: {preview:?}");
    button(&mut w, to, false);
    w.rest();
    let made = guides(&w);
    assert_eq!(made.len(), 1, "{made:?}");
    assert!(near(pin_x(&w, made[0].id), 4.03125, 1e-6), "the guide's PinX is 4.03125: {}", pin_x(&w, made[0].id));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn with_ruler_subdivisions_clear_a_guide_out_of_the_left_ruler_stands_where_it_is_let_go() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "snap.set", json!({"grid": false, "ruler": false}));
    let left = element_center(&w, "canvas.ruler.left");
    let to = at(&w, 4.028, 4.0);
    press_and_drag(&mut w, left, to);
    button(&mut w, to, false);
    w.rest();
    let made = guides(&w);
    assert_eq!(made.len(), 1, "{made:?}");
    let x = pin_x(&w, made[0].id);
    assert!(near(x, 4.028, 1e-4), "the guide stays where it is let go: {x}");
    assert!(!near(x, 4.03125, 1e-4), "no tick pulls it: {x}");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn with_alt_held_a_guide_out_of_the_left_ruler_stands_where_it_is_let_go() {
    let mut w = ruler_window();
    let left = element_center(&w, "canvas.ruler.left");
    let to = at(&w, 4.028, 4.0);
    drag_screen_with(&mut w, left, to, Modifiers::ALT);
    let made = guides(&w);
    assert_eq!(made.len(), 1, "{made:?}");
    let x = pin_x(&w, made[0].id);
    assert!(near(x, 4.028, 1e-4), "Alt turns snapping off: {x}");
    assert!(!near(x, 4.03125, 1e-4), "no tick pulls it under Alt: {x}");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_guide_dragged_later_stands_on_the_ruler_tick_it_is_let_go_beside() {
    let mut w = ruler_window();
    let id = add_guide(&mut w, "vertical", 4.3);
    let from = at(&w, 4.3, 6.5);
    let to = at(&w, 4.028, 6.5);
    press_and_drag(&mut w, from, to);
    let preview = w.state().drag_preview().expect("dragging a guide has a preview");
    assert!(near(preview.guide_at.unwrap(), 4.03125, 1e-6), "the preview is on the ruler tick: {preview:?}");
    button(&mut w, to, false);
    w.rest();
    let moved = guides(&w);
    assert_eq!(moved.len(), 1, "{moved:?}");
    assert!(near(pin_x(&w, id), 4.03125, 1e-6), "the guide's PinX is 4.03125: {}", pin_x(&w, id));
    assert_eq!(w.state().ui_panics(), 0);
}
