//! The marks of the Pencil on the ends of an ellipse's two axes.

use diacraft_ui_egui::theme::{Tokens, select};
use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::points::curve_marks::{marks_of, number, pencil_on, point_mark};
use crate::edit::points::edit_points::{WIDE, draw, near, near_p, next_undo, points, undo_steps};
use crate::edit::select_look::selection_look::outlines;
use crate::edit::text::editing::{at, drag_with, edit_window, hold, key, shape_ids};
use crate::support::{Rest, button, move_to};

// ---- an ellipse ------------------------------------------------------------------------------------------------------------------------

#[test]
fn an_ellipse_shows_four_marks_and_a_drag_of_one_turns_and_stretches_it() {
    let mut w = edit_window(WIDE);
    let id = draw(&mut w, json!({"page": 1, "tool": "ellipse", "points": [[2, 2], [4, 3]]}));
    pencil_on(&mut w, id);
    assert_eq!(marks_of(&w, "vertex").len(), 0, "{}", points(&w));
    assert_eq!(marks_of(&w, "point").len(), 4, "{}", points(&w));
    assert!(near_p(point_mark(&w, 1, 1), (4.0, 2.5)) && near_p(point_mark(&w, 1, 2), (3.0, 3.0)));
    let (steps, shapes) = (undo_steps(&w), shape_ids(&w).len());
    drag_with(&mut w, (4.0, 2.5), (4.0, 2.875), Modifiers::ALT);
    assert_eq!((undo_steps(&w), next_undo(&w).as_deref(), shape_ids(&w).len()), (steps + 1, Some("Edit Segment"), shapes));
    assert!((number(&w, id, "Width") - 2.0306).abs() < 5.0e-3 && (number(&w, id, "Height") - 1.1997).abs() < 5.0e-3);
    assert!(near(number(&w, id, "PinX"), 3.0) && near(number(&w, id, "PinY"), 2.5), "the pin stays");
    assert!(near_p(point_mark(&w, 1, 1), (4.0, 2.875)));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_box_during_the_drag_of_an_end_is_the_box_the_release_makes() {
    let mut w = edit_window(WIDE);
    let id = draw(&mut w, json!({"page": 1, "tool": "ellipse", "points": [[2, 2], [4, 3]]}));
    pencil_on(&mut w, id);
    let (from, to) = (at(&w, 4.0, 2.5), at(&w, 4.0, 2.875));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    hold(&mut w, Modifiers::ALT);
    button(&mut w, from, true);
    for step in 1..=5 {
        move_to(&mut w, from + (to - from) * (step as f32 / 5.0));
    }
    let during = outlines(&w, Tokens::light().select_box, select::BOX_LINE);
    button(&mut w, to, false);
    hold(&mut w, Modifiers::NONE);
    w.rest();
    let after = outlines(&w, Tokens::light().select_box, select::BOX_LINE);
    assert_eq!((during.len(), after.len()), (1, 1), "{during:?} {after:?}");
    assert!((during[0].min - after[0].min).length() < 1.0 && (during[0].max - after[0].max).length() < 1.0, "{during:?} {after:?}");
}

#[test]
fn tab_steps_through_the_marks_of_an_ellipse_and_the_arrows_move_the_end_selected() {
    let mut w = edit_window(WIDE);
    let id = draw(&mut w, json!({"page": 1, "tool": "ellipse", "points": [[2, 2], [4, 3]]}));
    pencil_on(&mut w, id);
    for want in [1, 2, 3, 4, 1] {
        key(&mut w, Key::Tab, Modifiers::NONE);
        assert_eq!(points(&w)["point"], json!(want), "{}", points(&w));
    }
    let before = point_mark(&w, 1, 1);
    let steps = undo_steps(&w);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert_eq!((undo_steps(&w), next_undo(&w).as_deref()), (steps + 1, Some("Edit Segment")));
    assert!(point_mark(&w, 1, 1).0 > before.0, "{:?}", point_mark(&w, 1, 1));
    assert_eq!(points(&w)["point"], json!(1), "the end stays selected");
    assert_eq!(shape_ids(&w), vec![id]);
    assert_eq!(w.state().ui_panics(), 0);
}
