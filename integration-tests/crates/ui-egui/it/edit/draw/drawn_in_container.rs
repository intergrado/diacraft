//! A shape drawn with a tool of the window inside a container goes with the container.

use egui::Modifiers;
use serde_json::json;

use crate::edit::text::editing::{drag_with, edit_window, frame_of, shape_ids};
use crate::support::run_command;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-3
}

/// A rectangle drawn with the Rectangle tool inside a container joins it, and moving the container takes it along.
#[test]
fn a_rectangle_drawn_with_the_tool_in_a_container_goes_with_the_container() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "container.add", json!({"page": 1, "x": 5.5, "y": 4.5, "width": 4.0, "height": 3.0}));
    let container = shape_ids(&w)[0];
    run_command(&mut w, "tool.rectangle", json!({}));
    drag_with(&mut w, (4.0, 4.0), (5.0, 5.0), Modifiers::NONE);
    let drawn = shape_ids(&w).into_iter().find(|id| *id != container).expect("the drawn rectangle");
    let info = w.state_mut().execute("container.info", &json!({"ids": [container]})).unwrap();
    assert!(info["containers"][0]["members"].as_array().unwrap().iter().any(|m| m.as_u64() == Some(u64::from(drawn))), "{info}");
    let before = frame_of(&w, drawn);
    run_command(&mut w, "shape.move", json!({"ids": [container], "dx": 1.0, "dy": 0.5}));
    let after = frame_of(&w, drawn);
    assert!(near(after.0, before.0 + 1.0) && near(after.1, before.1 + 0.5), "the box goes with the container: {before:?} to {after:?}");
    assert_eq!(w.state().ui_panics(), 0);
}
