//! The rows of the Group menu for a shape Convert to Group made a group with no members: a rectangle and a drawn line. Each row is live or grey as the engine then
//! answers, and Ungroup makes the shape a plain one again.

use diacraft_doc::{Owner, ShapeType};
use serde_json::{Value, json};

use crate::edit::text::editing::edit_window;
use crate::support::{Rest, Window, run_command};

fn draw(w: &mut Window, params: Value) -> u32 {
    let answer = w.state_mut().execute("shape.draw", &params).unwrap();
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn select(w: &mut Window, ids: &[u32]) {
    w.state_mut().select(ids);
    w.rest();
}

fn kind_of(w: &Window, id: u32) -> ShapeType {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    doc.shape(&at).unwrap().kind.clone()
}

/// Whether Group, Ungroup and Convert to Group are live for the selection.
fn rows(w: &Window) -> (bool, bool, bool) {
    let live = |id: &str| w.state().command_enabled(id).is_ok();
    (live("arrange.group"), live("arrange.ungroup"), live("arrange.convert_to_group"))
}

/// The rows of a plain shape, then of the group with no members Convert to Group makes of it, checked against the engine, then of the plain shape Ungroup gives back.
fn assert_rows_follow_the_shape(w: &mut Window, id: u32) {
    select(w, &[id]);
    assert_eq!(rows(w), (true, false, true), "a plain shape");
    run_command(w, "arrange.convert_to_group", json!({}));
    w.rest();
    assert_eq!(kind_of(w, id), ShapeType::Group);
    select(w, &[id]);
    assert_eq!(rows(w), (false, true, false), "a group with no members");
    for refused in ["shape.group", "shape.convert_to_group"] {
        assert!(w.state_mut().execute(refused, &json!({"ids": [id]})).is_err(), "{refused} refuses what its row refuses");
    }
    run_command(w, "arrange.ungroup", json!({}));
    w.rest();
    assert_eq!(kind_of(w, id), ShapeType::Shape, "Ungroup makes it a plain shape again");
    assert_eq!(w.state().selection(), [id], "it stays selected");
    assert_eq!(rows(w), (true, false, true), "a plain shape again");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_converted_rectangle_has_ungroup_live_and_group_and_convert_to_group_grey() {
    let mut w = edit_window([1280.0, 900.0]);
    let id = draw(&mut w, json!({"page": 1, "tool": "rectangle", "points": [[2, 5], [4, 6]]}));
    assert_rows_follow_the_shape(&mut w, id);
}

#[test]
fn a_converted_line_has_ungroup_live_and_group_and_convert_to_group_grey() {
    let mut w = edit_window([1280.0, 900.0]);
    let id = draw(&mut w, json!({"page": 1, "tool": "line", "points": [[2, 3], [5, 4]]}));
    assert_rows_follow_the_shape(&mut w, id);
}

/// The Pencil on a converted rectangle, and on a converted line, shows its vertices as on the plain shape.
#[test]
fn the_pencil_shows_the_vertices_of_a_converted_shape() {
    let mut w = edit_window([1280.0, 900.0]);
    let rectangle = draw(&mut w, json!({"page": 1, "tool": "rectangle", "points": [[2, 5], [4, 6]]}));
    let line = draw(&mut w, json!({"page": 1, "tool": "line", "points": [[2, 3], [5, 4]]}));
    for id in [rectangle, line] {
        w.state_mut().execute("shape.convert_to_group", &json!({"ids": [id]})).unwrap();
        select(&mut w, &[id]);
        run_command(&mut w, "tool.pencil", json!({}));
        w.rest();
        let state = w.state().window_state()["points"].clone();
        assert!(state["marks"].as_array().is_some_and(|marks| !marks.is_empty()), "shape {id}: {state}");
        run_command(&mut w, "tool.pointer", json!({}));
        w.rest();
    }
}
