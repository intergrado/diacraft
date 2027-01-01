//! The marks of the Pencil on the inner points of a freehand curve.

use egui::{Key, Modifiers};
use serde_json::{Value, json};

use crate::edit::points::edit_points::{WIDE, draw, near_p, next_undo, points, undo_steps};
use crate::edit::text::editing::{click_at, drag_with, edit_window, key, shape_ids};
use crate::support::{Rest, Window, run_command};

/// The marks of `kind` the window says it shows.
pub(crate) fn marks_of(w: &Window, kind: &str) -> Vec<Value> {
    points(w)["marks"].as_array().map(|all| all.iter().filter(|m| m["kind"] == kind).cloned().collect()).unwrap_or_default()
}

pub(crate) fn place(mark: &Value) -> (f64, f64) {
    (mark["at"][0].as_f64().unwrap(), mark["at"][1].as_f64().unwrap())
}

/// The mark of the control point `point` (from 1) of row `row`.
pub(crate) fn point_mark(w: &Window, row: u64, point: u64) -> (f64, f64) {
    let found = marks_of(w, "point");
    place(found.iter().find(|m| m["row"] == row && m["point"] == point).unwrap_or_else(|| panic!("no point {point} of row {row}: {found:?}")))
}

pub(crate) fn pencil_on(w: &mut Window, id: u32) {
    w.state_mut().select(&[id]);
    run_command(w, "tool.pencil", json!({}));
    w.rest();
}

pub(crate) fn number(w: &Window, id: u32, cell: &str) -> f64 {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
    diacraft_doc::Resolver::new(doc)
        .resolve(&diacraft_doc::SheetRef::Shape(at), &diacraft_doc::CellAddr::direct(cell))
        .and_then(|f| f.value.cell?.value.as_ref()?.number())
        .unwrap()
}

// ---- the inner points of a curve -------------------------------------------------------------------------------------------------------

/// A freehand curve from (2, 3) to (6, 3).
fn wave(w: &mut Window) -> u32 {
    draw(
        w,
        json!({"page": 1, "tool": "freeform", "points": [[2, 3], [2.5, 3.8], [3, 4], [3.5, 3.7], [4, 3], [4.5, 2.3], [5, 2], [5.5, 2.3], [6, 3]]}),
    )
}

#[test]
fn a_freeform_curve_shows_a_mark_at_each_inner_point_and_a_drag_moves_one() {
    let mut w = edit_window(WIDE);
    let id = wave(&mut w);
    pencil_on(&mut w, id);
    let listed = w.state_mut().execute("shape.vertices", &json!({"id": id})).unwrap()["sections"][0]["rows"][1]["points"].as_array().unwrap().len();
    assert!(listed >= 5);
    assert_eq!(marks_of(&w, "vertex").len(), 2, "the two ends: {}", points(&w));
    assert_eq!(marks_of(&w, "point").len(), listed, "one for each inner point: {}", points(&w));
    assert_eq!(marks_of(&w, "control").len(), 0, "a curve has no middle mark");
    let from = point_mark(&w, 2, 2);
    let (steps, shapes) = (undo_steps(&w), shape_ids(&w).len());
    drag_with(&mut w, from, (from.0 + 0.25, from.1 + 0.5), Modifiers::ALT);
    assert_eq!(
        (undo_steps(&w), next_undo(&w).as_deref(), shape_ids(&w).len()),
        (steps + 1, Some("Edit Segment"), shapes),
        "one step, and nothing drawn"
    );
    assert!(near_p(point_mark(&w, 2, 2), (from.0 + 0.25, from.1 + 0.5)), "{:?}", point_mark(&w, 2, 2));
    assert_eq!(marks_of(&w, "point").len(), listed);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_point_of_a_curve_is_selected_by_a_click_and_delete_leaves_it() {
    let mut w = edit_window(WIDE);
    let id = wave(&mut w);
    pencil_on(&mut w, id);
    let from = point_mark(&w, 2, 3);
    let steps = undo_steps(&w);
    click_at(&mut w, from.0, from.1);
    assert_eq!((points(&w)["vertex"].clone(), points(&w)["point"].clone()), (json!([0, 2]), json!(3)), "{}", points(&w));
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert_eq!((undo_steps(&w), shape_ids(&w)), (steps, vec![id]), "neither the point nor the shape is deleted");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(points(&w)["point"], Value::Null);
    assert_eq!(w.state().ui_panics(), 0);
}
