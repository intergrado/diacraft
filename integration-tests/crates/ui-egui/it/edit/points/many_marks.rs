//! A shape whose marks are more than the window draws: at most 4,096 of them together, and `ui.inspect` says that some were cut.

use serde_json::json;

use crate::edit::points::curve_marks::{marks_of, pencil_on};
use crate::edit::points::edit_points::{WIDE, draw, points};
use crate::edit::text::editing::edit_window;

#[test]
fn a_curve_of_five_thousand_points_shows_its_ends_alone_and_says_it_was_cut() {
    let mut w = edit_window(WIDE);
    let id = draw(&mut w, json!({"page": 1, "tool": "freeform", "points": [[2, 3], [3, 4], [4, 3], [5, 2], [6, 3]]}));
    pencil_on(&mut w, id);
    assert_eq!(points(&w)["cut"], json!(false), "{}", points(&w));
    let constructor = format!("NURBS(1000,3,0,0{})", ",0.5,0.5,0,1".repeat(5_000));
    w.state_mut().execute("sheet.set_cell", &json!({"id": id, "cell": "Geometry1.E2", "formula": constructor})).unwrap();
    pencil_on(&mut w, id);
    assert_eq!(points(&w)["cut"], json!(true), "the cut is said");
    assert_eq!((marks_of(&w, "vertex").len(), marks_of(&w, "point").len()), (2, 0), "the ends alone");
    assert_eq!(w.state().ui_panics(), 0);
}
