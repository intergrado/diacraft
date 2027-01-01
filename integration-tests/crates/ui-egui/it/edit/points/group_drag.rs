//! The Pencil and a selected group: no marks, and a drag that begins on the group moves it.

use egui::Modifiers;
use serde_json::{Value, json};

use crate::edit::points::curve_marks::{marks_of, number, pencil_on};
use crate::edit::points::edit_points::{WIDE, draw, near, next_undo, points, undo_steps};
use crate::edit::text::editing::{drag_with, edit_window, shape_ids};
use crate::support::{Rest, Window};

// ---- a group ---------------------------------------------------------------------------------------------------------------------------

/// Two rectangles grouped, selected, and the Pencil on.
fn grouped(w: &mut Window) -> (u32, u32, u32) {
    let a = draw(w, json!({"page": 1, "tool": "rectangle", "points": [[2, 4], [3, 5]]}));
    let b = draw(w, json!({"page": 1, "tool": "rectangle", "points": [[4, 4], [5, 5]]}));
    let group = w.state_mut().execute("shape.group", &json!({"ids": [a, b]})).unwrap()["id"].as_u64().unwrap() as u32;
    pencil_on(w, group);
    (a, b, group)
}

#[test]
fn a_selected_group_has_no_marks_and_a_drag_with_the_pencil_on_it_moves_it() {
    let mut w = edit_window(WIDE);
    let (_, _, group) = grouped(&mut w);
    assert_eq!(points(&w), Value::Null);
    let pin = (number(&w, group, "PinX"), number(&w, group, "PinY"));
    let (steps, shapes) = (undo_steps(&w), shape_ids(&w).len());
    // From a corner of the group, which is a corner of a member.
    drag_with(&mut w, (2.0, 5.0), (3.0, 6.0), Modifiers::ALT);
    assert_eq!((undo_steps(&w), shape_ids(&w).len()), (steps + 1, shapes), "one step, and nothing drawn");
    assert!(near(number(&w, group, "PinX"), pin.0 + 1.0) && near(number(&w, group, "PinY"), pin.1 + 1.0));
    assert_eq!(next_undo(&w).as_deref(), Some("Move Object"), "as the Pointer Tool names it");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_member_selected_in_a_group_keeps_its_marks_and_a_drag_outside_draws() {
    let mut w = edit_window(WIDE);
    let (a, _, _) = grouped(&mut w);
    w.state_mut().select(&[a]);
    w.rest();
    assert_eq!(marks_of(&w, "vertex").len(), 4, "{}", points(&w));
    let shapes = shape_ids(&w).len();
    drag_with(&mut w, (7.0, 7.0), (8.0, 8.0), Modifiers::NONE);
    assert_eq!(shape_ids(&w).len(), shapes + 1, "the Pencil draws over empty paper");
}
