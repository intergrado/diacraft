//! Line, Arc and the Pencil move an inner corner of the selected path, and Freeform draws from it.

use egui::Modifiers;
use serde_json::json;

use crate::edit::points::edit_points::{draw, mark, near_p, next_undo, points, undo_steps};
use crate::edit::points::tool_marks::path_with;
use crate::edit::text::editing::{click_at, drag_with, shape_ids};
use crate::support::{Rest, run_command};

#[test]
fn line_arc_and_the_pencil_move_an_inner_corner_in_one_step_and_freeform_draws_from_it() {
    for tool in ["tool.line", "tool.arc", "tool.pencil"] {
        let (mut w, id) = path_with(tool);
        let (steps, shapes) = (undo_steps(&w), shape_ids(&w).len());
        drag_with(&mut w, (6.0, 3.0), (7.0, 2.0), Modifiers::ALT);
        assert_eq!((undo_steps(&w), next_undo(&w).as_deref(), shape_ids(&w).len()), (steps + 1, Some("Edit Segment"), shapes), "{tool}");
        assert!(near_p(mark(&w, "vertex", 2), (7.0, 2.0)), "{tool}: {:?}", mark(&w, "vertex", 2));
        assert_eq!(points(&w)["shape"], json!(id), "{tool}");
    }
    let (mut w, id) = path_with("tool.freeform");
    let shapes = shape_ids(&w).len();
    drag_with(&mut w, (6.0, 3.0), (7.0, 2.0), Modifiers::NONE);
    assert_eq!(shape_ids(&w).len(), shapes + 1, "Freeform begins a new shape there");
    assert!(!shape_ids(&w).is_empty() && shape_ids(&w).contains(&id));
}

#[test]
fn a_click_on_a_corner_of_the_selected_path_keeps_it_and_selects_the_corner_though_a_shape_lies_over_it() {
    for tool in ["tool.line", "tool.arc", "tool.freeform", "tool.pencil"] {
        let (mut w, id) = path_with("tool.pointer");
        draw(&mut w, json!({"page": 1, "tool": "rectangle", "points": [[5.5, 2.5], [6.5, 3.5]]}));
        w.state_mut().select(&[id]);
        run_command(&mut w, tool, json!({}));
        w.rest();
        click_at(&mut w, 6.0, 3.0);
        assert_eq!(w.state().selection(), [id], "{tool}: the path stays selected");
        assert_eq!(points(&w)["vertex"], json!([0, 2]), "{tool}: {}", points(&w));
    }
}
