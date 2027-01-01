//! A path goes on from its first end too, with the Pencil also a path of several segments, and a click on the end still selects it for
//! the next drag to move.

use egui::Modifiers;
use serde_json::json;

use crate::edit::points::curve_marks::marks_of;
use crate::edit::points::edit_points::{next_undo, points, undo_steps};
use crate::edit::points::tool_marks::path_with;
use crate::edit::text::editing::{click_at, drag_with, shape_ids};

#[test]
fn the_pencil_goes_on_from_the_first_end_of_a_longer_path_and_a_clicked_end_still_moves() {
    let (mut w, id) = path_with("tool.pencil");
    let shapes = shape_ids(&w).len();
    drag_with(&mut w, (4.0, 3.0), (2.5, 2.0), Modifiers::ALT);
    assert_eq!((shape_ids(&w).len(), next_undo(&w).as_deref()), (shapes, Some("Add Segment")), "one shape with a segment more");
    assert_eq!(marks_of(&w, "vertex").len(), 5, "{}", points(&w));
    // A click selects the first end, and the next drag moves it.
    click_at(&mut w, 2.5, 2.0);
    let steps = undo_steps(&w);
    drag_with(&mut w, (2.5, 2.0), (2.0, 2.5), Modifiers::ALT);
    assert_eq!((undo_steps(&w), next_undo(&w).as_deref()), (steps + 1, Some("Edit Segment")));
    assert_eq!(marks_of(&w, "vertex").len(), 5, "moved and not gone on: {}", points(&w));
    assert_eq!(points(&w)["shape"], json!(id));
}
