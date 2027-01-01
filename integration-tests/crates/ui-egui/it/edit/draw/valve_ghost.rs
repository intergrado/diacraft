//! The outline of a dragged valve of Pipes and Valves. Each stands on a white box with no line, which covers the pipe under it: the box is on no page, so it is no part of the outline, and
//! its fill hides nothing behind the drag.

use serde_json::json;

use crate::edit::draw::lock_ghost::{execute, ghosts, press_and_move, release, same, screen_box, window};
use crate::edit::text::editing::at;

/// A gate valve, sized to be taken in the middle, dragged: its outline is the two triangles of its bow tie, and no box.
#[test]
fn the_outline_of_a_dragged_valve_has_no_box() {
    let mut w = window();
    execute(&mut w, "stencil.open", json!({"id": "valves-1"}));
    let params = json!({"stencil": "valves-1", "master": "valves-1.gate-valve", "page": 1, "x": 4.0, "y": 5.0});
    let id = u32::try_from(execute(&mut w, "shape.drop", params)["id"].as_u64().unwrap()).unwrap();
    execute(&mut w, "shape.size", json!({"ids": [id], "width": 2.0, "height": 1.0, "page": 1}));
    w.state_mut().select(&[]);
    let (from, to) = (at(&w, 4.0, 5.0), at(&w, 5.5, 6.0));
    press_and_move(&mut w, from, to);
    let found = ghosts(&w);
    let whole = screen_box(&w, id, (1.5, 1.0));
    assert!(!found.iter().any(|g| same(*g, whole)), "a box round the valve: {found:?}");
    assert_eq!(found.len(), 2, "the two triangles of the bow tie: {found:?}");
    release(&mut w, to);
    assert_eq!(w.state().ui_panics(), 0);
}
