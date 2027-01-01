//! What is recorded, and what is not, for each command: a value that names a shape keeps the command from being recorded, and so does a move, a turn by a key or a drop.

use serde_json::{Value, json};

use super::Action;

fn of(id: &str, params: Value) -> Option<Action> {
    Action::of(id, &params, &json!({}), false).map(|(_, action)| action)
}

/// The change the command records, its name and values, where the Size & Position pane sent it when `typed`.
fn change(id: &str, params: Value, typed: bool) -> Option<(&'static str, Value)> {
    match Action::of(id, &params, &json!({}), typed).map(|(_, action)| action) {
        Some(Action::Change { command, params }) => Some((command, params)),
        _ => None,
    }
}

#[test]
fn a_command_that_names_a_shape_is_not_recorded() {
    assert!(of("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 1], [2, 2]]})).is_some());
    for key in ["continue", "begin", "end"] {
        assert_eq!(of("shape.draw", json!({"page": 1, key: {"id": 3}})), None, "{key}");
    }
    assert_eq!(of("shape.duplicate", json!({"ids": [1], "into_group": 3})), None);
    assert_eq!(of("connector.add", json!({"from": {"id": 1}, "to": {"x": 2, "y": 2}})), None);
    assert!(of("connector.add", json!({"from": {"x": 1, "y": 1}, "to": {"x": 2, "y": 2}})).is_some());
}

#[test]
fn what_is_never_done_again_records_nothing() {
    let drop = json!({"command": "shape.drop", "params": {"master": "rectangle", "page": 1}});
    for (id, params) in [
        ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 1.0, "y": 1.0})),
        ("command.batch", json!({"commands": [drop, drop]})),
        ("shape.move", json!({"ids": [1], "dx": 1.0, "dy": 0.0, "page": 1})),
        ("shape.move_by", json!({"ids": [1], "dx": 1.0, "page": 1})),
        ("shape.flip", json!({"ids": [1], "axis": "horizontal", "page": 1})),
        ("shape.resize", json!({"id": 1, "x": 0, "y": 0, "width": 2, "height": 2, "page": 1})),
        ("shape.delete", json!({"ids": [1], "page": 1})),
        ("edit.cut", json!({"ids": [1], "page": 1})),
        ("edit.undo", json!({})),
        ("edit.redo", json!({})),
        ("page.add", json!({})),
        ("page.select", json!({"id": 1})),
        ("shape.set_text", json!({"id": 1, "text": "a"})),
        ("shape.relayout", json!({"ids": [1], "page": 1})),
    ] {
        assert_eq!(of(id, params), None, "{id}");
    }
}

#[test]
fn a_turn_is_done_again_only_where_it_was_typed_in_size_and_position() {
    let turn = json!({"ids": [1], "angle": 30.0, "page": 1});
    assert_eq!(change("shape.rotate", turn.clone(), false), None, "a key or the handle");
    assert_eq!(change("shape.rotate", turn.clone(), true), Some(("shape.rotate", turn)));
}

#[test]
fn a_change_of_the_selection_is_recorded_only_where_it_names_shapes() {
    let fill = json!({"ids": [1], "page": 1, "fill": "#FF0000"});
    assert_eq!(change("shape.format", fill, false).unwrap().0, "shape.format");
    assert_eq!(change("connector.line_jumps", json!({"page": 1, "show": true}), false), None, "of the page");
    assert_eq!(change("edit.paste_hyperlink", json!({"page": 1, "address": "a"}), false), None, "it goes to the page");
    let linked = json!({"ids": [1], "page": 1, "address": "a"});
    assert_eq!(change("edit.paste_hyperlink", linked, false).unwrap().0, "edit.paste_hyperlink", "on shapes it is a change of them");
    assert_eq!(change("text.format", json!({"ids": [1], "bold": true, "start": 0, "end": 2}), false), None, "of the characters");
}

#[test]
fn a_batch_is_one_change_where_each_step_changes_the_same_shapes() {
    let step = |ids: Value| json!({"command": "shape.format", "params": {"ids": ids, "page": 1, "fill": "#FF0000"}});
    let text = json!({"command": "text.format", "params": {"ids": [1], "page": 1, "bold": true}});
    assert_eq!(change("command.batch", json!({"commands": [step(json!([1])), text], "label": "Paste Format"}), false).unwrap().0, "command.batch");
    assert_eq!(change("command.batch", json!({"commands": [step(json!([1])), step(json!([2]))]}), false), None, "other shapes");
    let delete = json!({"command": "shape.delete", "params": {"ids": [1]}});
    assert_eq!(change("command.batch", json!({"commands": [step(json!([1])), delete]}), false), None, "a step that is never done again");
    assert_eq!(change("command.batch", json!({"commands": []}), false), None);
}

#[test]
fn a_size_a_place_an_end_or_a_length_in_a_batch_is_a_handle_s_drag() {
    for command in ["shape.size", "shape.place", "shape.set_end", "shape.set_length", "shape.segment_bend"] {
        let one = json!({"commands": [{"command": command, "params": {"ids": [1], "page": 1}}], "label": "Size Object"});
        assert_eq!(change("command.batch", one, false), None, "{command}");
    }
    assert!(change("shape.size", json!({"ids": [1], "width": 2.0, "page": 1}), false).is_some(), "sent by itself, as the pane sends it");
}

#[test]
fn a_turn_in_a_batch_is_not_done_again() {
    // The pane sends a typed angle as one `shape.rotate`, so a batch holds a turn only where a handle or a program made it.
    let one = json!({"commands": [{"command": "shape.rotate", "params": {"ids": [1, 2], "angle": 90.0, "page": 1}}], "label": "Rotate Shape"});
    assert_eq!(change("command.batch", one.clone(), true), None);
    assert_eq!(change("command.batch", one, false), None);
}

#[test]
fn what_is_made_again_takes_the_page_on_view_and_its_zoom() {
    let (command, params) = Action::on("shape.draw", &json!({"page": 1, "tool": "rectangle", "zoom": 1.0}), 4, Some(2.0));
    assert_eq!((command, &params["page"], &params["tool"], &params["zoom"]), ("shape.draw", &json!(4), &json!("rectangle"), &json!(2.0)));
    let batch = json!({"commands": [{"command": "shape.format", "params": {"page": 1}}], "label": "Paste Format"});
    let (_, params) = Action::on("command.batch", &batch, 4, None);
    assert_eq!((&params["commands"][0]["params"]["page"], &params["label"]), (&json!(4), &json!("Paste Format")));
}
