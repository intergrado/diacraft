//! The marks of the Pencil on a connector: one at each end, which moves the end, and one on its middle leg, which moves the leg.

use egui::Modifiers;
use serde_json::{Value, json};

use crate::edit::points::curve_marks::{marks_of, number, pencil_on, place};
use crate::edit::points::edit_points::{WIDE, draw, next_undo, points, undo_steps};
use crate::edit::text::editing::{drag_with, edit_window, shape_ids};
use crate::support::{Rest, Window, run_command};

/// The formula a cell of shape `id` holds.
fn formula(w: &Window, id: u32, cell: &str) -> Option<String> {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
    doc.shape(&at).unwrap().sheet.cell(cell).and_then(|c| c.formula.text().map(str::to_owned))
}

/// How many ends of the connector `id` are glued.
fn glued(w: &Window, id: u32) -> usize {
    w.state().session().document().unwrap().page(1).unwrap().connects.iter().filter(|c| c.from_sheet == id).count()
}

// ---- a connector -----------------------------------------------------------------------------------------------------------------------

/// Two rectangles level with each other and a connector glued from one to the other.
fn joined(w: &mut Window) -> (u32, u32, u32) {
    let a = draw(w, json!({"page": 1, "tool": "rectangle", "points": [[2, 4], [3, 5]]}));
    let b = draw(w, json!({"page": 1, "tool": "rectangle", "points": [[6, 4], [7, 5]]}));
    let answer = w.state_mut().execute("connector.add", &json!({"from": {"id": a}, "to": {"id": b}})).unwrap();
    (a, b, u32::try_from(answer["id"].as_u64().unwrap()).unwrap())
}

#[test]
fn the_pencil_shows_three_marks_on_a_connector_and_the_middle_one_moves_its_leg() {
    let mut w = edit_window(WIDE);
    let (_, _, link) = joined(&mut w);
    pencil_on(&mut w, link);
    let state = points(&w);
    assert_eq!(state["shape"], json!(link), "{state}");
    assert_eq!((marks_of(&w, "end").len(), marks_of(&w, "leg").len(), state["marks"].as_array().unwrap().len()), (2, 1, 3), "{state}");
    assert!(w.state().element("connector.leg.0").is_none(), "no Pointer Tool handle");
    let held: Vec<_> = ["PinX", "PinY", "Width", "Height"].iter().map(|c| formula(&w, link, c)).collect();
    let middle = place(&marks_of(&w, "leg")[0]);
    let (steps, shapes) = (undo_steps(&w), shape_ids(&w).len());
    drag_with(&mut w, middle, (middle.0, middle.1 + 0.625), Modifiers::ALT);
    assert_eq!((undo_steps(&w), next_undo(&w).as_deref(), shape_ids(&w).len()), (steps + 1, Some("Manual Edit"), shapes));
    assert_eq!(glued(&w, link), 2, "both ends stay glued");
    assert!(place(&marks_of(&w, "leg")[0]).1 > middle.1 + 0.3, "the leg went up: {}", points(&w));
    assert_eq!(held, ["PinX", "PinY", "Width", "Height"].iter().map(|c| formula(&w, link, c)).collect::<Vec<_>>(), "the frame keeps its formulas");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_drag_of_an_end_mark_of_a_connector_moves_the_end_and_draws_nothing() {
    let mut w = edit_window(WIDE);
    let (_, _, link) = joined(&mut w);
    pencil_on(&mut w, link);
    let marks = marks_of(&w, "end");
    let end = place(marks.iter().find(|m| m["end"] == "end").unwrap());
    let (steps, shapes) = (undo_steps(&w), shape_ids(&w).len());
    drag_with(&mut w, end, (end.0, end.1 + 1.5), Modifiers::ALT);
    assert_eq!((undo_steps(&w), shape_ids(&w).len()), (steps + 1, shapes), "one step, and no new line");
    assert_eq!(glued(&w, link), 1, "the end was pulled off its shape");
    assert!((number(&w, link, "EndY") - (end.1 + 1.5)).abs() < 2.0e-2, "{}", number(&w, link, "EndY"));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_connector_with_free_ends_and_a_leg_of_its_own_has_the_marks_too() {
    let mut w = edit_window(WIDE);
    let answer = w.state_mut().execute("connector.add", &json!({"from": {"x": 3, "y": 3}, "to": {"x": 6, "y": 5}})).unwrap();
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    pencil_on(&mut w, id);
    assert_eq!(marks_of(&w, "end").len(), 2, "{}", points(&w));
    assert_eq!(marks_of(&w, "leg").len(), 1, "{}", points(&w));
    run_command(&mut w, "tool.pointer", json!({}));
    w.rest();
    assert_eq!(points(&w), Value::Null);
}
