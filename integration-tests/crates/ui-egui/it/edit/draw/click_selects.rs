//! A click of the Pencil selects the shape under it, but a click on an end of the selected path keeps that path selected and selects its end.

use serde_json::json;

use crate::edit::points::edit_points::{WIDE, draw, points};
use crate::edit::text::editing::{click_at, edit_window};
use crate::support::{Rest, run_command};

#[test]
fn a_pencil_click_on_an_end_of_the_selected_path_keeps_it_though_another_shape_lies_over_that_end() {
    let mut w = edit_window(WIDE);
    let path = draw(&mut w, json!({"page": 1, "tool": "line", "points": [[2, 4], [4, 4]]}));
    draw(&mut w, json!({"page": 1, "tool": "line", "points": [[4, 4], [4, 5]], "continue": path}));
    // A rectangle drawn after it, over the path's end at (4, 5).
    draw(&mut w, json!({"page": 1, "tool": "rectangle", "points": [[3.5, 4.5], [4.5, 5.5]]}));
    w.state_mut().select(&[path]);
    run_command(&mut w, "tool.pencil", json!({}));
    w.rest();
    click_at(&mut w, 4.0, 5.0);
    assert_eq!(w.state().selection(), [path], "the path stays selected");
    assert_eq!(points(&w)["vertex"], json!([0, 3]), "and its end vertex is selected: {}", points(&w));
}
