//! A click that draws nothing selects with every drawing tool: the shape under it, or nothing on empty paper.

use serde_json::json;

use crate::edit::points::edit_points::{WIDE, draw};
use crate::edit::text::editing::{click_at, edit_window, shape_ids};
use crate::support::{Rest, run_command};

#[test]
fn a_click_with_every_drawing_tool_selects_the_shape_under_it_and_empty_paper_clears() {
    for tool in ["tool.rectangle", "tool.ellipse", "tool.line", "tool.freeform", "tool.arc", "tool.pencil"] {
        let mut w = edit_window(WIDE);
        let shape = draw(&mut w, json!({"page": 1, "tool": "rectangle", "points": [[2, 2], [3, 3]]}));
        run_command(&mut w, tool, json!({}));
        w.state_mut().select(&[]);
        w.rest();
        click_at(&mut w, 2.5, 2.5);
        assert_eq!(w.state().selection(), [shape], "{tool}: the shape under the click");
        click_at(&mut w, 6.0, 6.0);
        assert!(w.state().selection().is_empty(), "{tool}: empty paper clears the selection");
        assert_eq!(shape_ids(&w), [shape], "{tool}: nothing is drawn");
    }
}
