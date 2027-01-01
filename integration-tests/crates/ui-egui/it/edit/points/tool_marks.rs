//! What shows on the one shape selected while a drawing tool is on: the Rectangle and Ellipse tools
//! show the handles, which take no drag; Line, Arc and Freeform show a square at every corner and at both ends, Freeform its curves' control points too; with several shapes
//! selected there are outlines alone.

use egui::Modifiers;
use serde_json::json;

use crate::edit::points::curve_marks::marks_of;
use crate::edit::points::edit_points::{WIDE, draw, pencil_on_a_path, points};
use crate::edit::select_look::selection_look::handles;
use crate::edit::text::editing::{drag_with, edit_window, shape_ids};
use crate::support::{Rest, Window, run_command};

/// The open path (4,3), (6,3), (6,4), (4,4) of three segments, selected, with `tool` on.
pub(crate) fn path_with(tool: &str) -> (Window, u32) {
    let mut w = edit_window(WIDE);
    let id = pencil_on_a_path(&mut w);
    run_command(&mut w, tool, json!({}));
    w.rest();
    (w, id)
}

#[test]
fn line_and_arc_show_a_square_at_every_corner_and_end_and_no_handle() {
    for tool in ["tool.line", "tool.arc", "tool.freeform"] {
        let (w, id) = path_with(tool);
        assert_eq!(points(&w)["shape"], json!(id), "{tool}: {}", points(&w));
        assert_eq!((marks_of(&w, "vertex").len(), marks_of(&w, "control").len(), marks_of(&w, "point").len()), (4, 0, 0), "{tool}");
        assert!(handles(&w).is_empty(), "{tool}: no sizing handle under the marks");
    }
    let (w, _) = path_with("tool.pencil");
    assert_eq!((marks_of(&w, "vertex").len(), marks_of(&w, "control").len()), (4, 3), "the Pencil keeps the middles");
}

#[test]
fn freeform_shows_the_control_points_of_its_curves_and_line_does_not() {
    let mut w = edit_window(WIDE);
    let id = draw(&mut w, json!({"page": 1, "tool": "freeform", "points": [[2, 3], [3, 4], [4, 3], [5, 2], [6, 3]]}));
    w.state_mut().select(&[id]);
    run_command(&mut w, "tool.freeform", json!({}));
    w.rest();
    assert!(!marks_of(&w, "point").is_empty(), "{}", points(&w));
    run_command(&mut w, "tool.line", json!({}));
    w.rest();
    assert!(marks_of(&w, "point").is_empty(), "{}", points(&w));
}

#[test]
fn rectangle_and_ellipse_show_the_eight_handles_and_a_drag_on_one_draws() {
    for tool in ["tool.rectangle", "tool.ellipse"] {
        let mut w = edit_window(WIDE);
        let id = draw(&mut w, json!({"page": 1, "tool": "rectangle", "points": [[4, 3], [6, 4]]}));
        w.state_mut().select(&[id]);
        run_command(&mut w, tool, json!({}));
        w.rest();
        assert!(points(&w).is_null(), "{tool}");
        assert_eq!(handles(&w).len(), 8, "{tool}: the eight handles");
        drag_with(&mut w, (6.0, 4.0), (7.0, 5.0), Modifiers::NONE);
        assert_eq!(shape_ids(&w).len(), 2, "{tool}: a press on a handle draws");
    }
}

#[test]
fn several_shapes_selected_show_outlines_and_no_handles_or_points_with_any_drawing_tool() {
    for tool in ["tool.rectangle", "tool.ellipse", "tool.line", "tool.freeform", "tool.arc", "tool.pencil"] {
        let mut w = edit_window(WIDE);
        let a = draw(&mut w, json!({"page": 1, "tool": "rectangle", "points": [[2, 2], [3, 3]]}));
        let b = draw(&mut w, json!({"page": 1, "tool": "rectangle", "points": [[5, 5], [6, 6]]}));
        run_command(&mut w, tool, json!({}));
        w.state_mut().select(&[a, b]);
        w.rest();
        assert!(points(&w).is_null(), "{tool}");
        assert!(handles(&w).is_empty(), "{tool}: {:?}", handles(&w));
    }
}
