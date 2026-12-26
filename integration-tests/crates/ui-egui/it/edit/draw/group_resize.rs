//! The handles of a group resize it as `shape.resize` does: a member set to Reposition only keeps its size, in the preview the drag paints and at the release.

use diacraft_engine::draw::{shape_corners, shape_frame};
use egui::Rect;
use serde_json::json;

use crate::edit::draw::lock_ghost::{assert_ghost, execute, ghosts, press_and_move, release, select, window};
use crate::edit::text::editing::at;
use crate::support::Window;

/// A rectangle drawn with the tool, lower left (`x`, `y`), 1 by 1 inch.
fn drawn(w: &mut Window, x: f64, y: f64) -> u32 {
    let answer = execute(w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[x, y], [x + 1.0, y + 1.0]]}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// Where the box of a shape, a member too, is on the screen.
fn screen_box(w: &Window, id: u32) -> Rect {
    let corners = shape_corners(w.state().session().document().unwrap(), 1, id).unwrap();
    Rect::from_two_pos(at(w, corners[0].0, corners[0].1), at(w, corners[2].0, corners[2].1))
}

fn width(w: &Window, id: u32) -> f64 {
    shape_frame(w.state().session().document().unwrap(), 1, id).unwrap().width
}

#[test]
fn a_member_set_to_reposition_only_keeps_its_size_in_the_preview_of_the_handles_and_at_the_release() {
    let mut w = window();
    let a = drawn(&mut w, 3.0, 5.0);
    let b = drawn(&mut w, 5.0, 5.0);
    let answer = execute(&mut w, "shape.group", json!({"ids": [a, b], "page": 1}));
    let g = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    execute(&mut w, "shape.set_behavior", json!({"ids": [a], "in_group": "reposition", "page": 1}));
    select(&mut w, &[g]);
    // The group is 3 by 1 with its lower left at (3, 5): the corner handle at (6, 6) dragged to (9, 7) doubles it.
    let (from, to) = (at(&w, 6.0, 6.0), at(&w, 9.0, 7.0));
    press_and_move(&mut w, from, to);
    let painted = ghosts(&w);
    release(&mut w, to);
    assert!((width(&w, g) - 6.0).abs() < 1.0e-3, "the group: {}", width(&w, g));
    assert!((width(&w, a) - 1.0).abs() < 1.0e-3, "a keeps its width: {}", width(&w, a));
    assert!((width(&w, b) - 2.0).abs() < 1.0e-3, "b is scaled: {}", width(&w, b));
    assert_ghost("a", &painted, screen_box(&w, a));
    assert_ghost("b", &painted, screen_box(&w, b));
    assert_eq!(painted.len(), 2, "{painted:?}");
    assert_eq!(w.state().ui_panics(), 0);
}
