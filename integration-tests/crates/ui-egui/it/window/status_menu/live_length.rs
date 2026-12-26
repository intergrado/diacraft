//! The status bar's Length and Angle while an end of a line is dragged: they are of the end that stays and the place the drag
//! puts the other.

use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::draw::lock_ghost::{drop_at, execute, press_and_move, release, select, window};
use crate::edit::text::editing::{at, key, shape_ids};
use crate::support::{Window, move_to};

fn summary(w: &Window) -> String {
    w.state().selection_summary().expect("one line is selected")
}

/// Presses on the end of the line at (3, 1) and holds the button at (x, y), two frames there.
fn hold_end_at(w: &mut Window, x: f64, y: f64) {
    let (from, to) = (at(w, 3.0, 1.0), at(w, x, y));
    press_and_move(w, from, to);
    move_to(w, to);
}

/// A line from (1, 1) to (3, 1): its end held at (4, 5) reads 5 inches at 53.13 degrees, as before after Escape, and over a connection point reads the length to the point.
#[test]
fn a_lines_length_and_angle_follow_its_dragged_end() {
    let mut w = window();
    execute(&mut w, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 1.0], [3.0, 1.0]]}));
    let line = shape_ids(&w)[0];
    select(&mut w, &[line]);
    let before = "Length: 2 in   Angle: 0 deg";
    assert_eq!(summary(&w), before);

    hold_end_at(&mut w, 4.0, 5.0);
    assert_eq!(summary(&w), "Length: 5 in   Angle: 53.13 deg", "the end held at (4, 5), not let go");
    key(&mut w, Key::Escape, Modifiers::NONE);
    let to = at(&w, 4.0, 5.0);
    release(&mut w, to);
    assert_eq!(summary(&w), before, "Escape drops the drag");

    let square = drop_at(&mut w, "rectangle", (6.0, 4.0));
    execute(&mut w, "shape.size", json!({"ids": [square], "width": 1.5, "height": 1.0, "page": 1}));
    select(&mut w, &[line]);
    // Just off the middle of its left side, at (5.25, 4): within the reach of the connection point.
    hold_end_at(&mut w, 5.27, 4.02);
    let over = "Length: 5.202 in   Angle: 35.22 deg";
    assert_eq!(summary(&w), over, "the length to the connection point, not to the pointer");
    let to = at(&w, 5.27, 4.02);
    release(&mut w, to);
    assert_eq!(summary(&w), over, "and the line lands where it was read");
    assert_eq!(w.state().ui_panics(), 0);
}
