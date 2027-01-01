//! The names of the steps that move, size, turn and make shapes, as a program reads them.

use serde_json::{Value, json};

use diacraft_engine::Session;

use crate::{blank_session, run};

/// Runs `id` and answers the name of the step it made; the test fails when it made none.
#[track_caller]
fn named(s: &mut Session, id: &str, params: Value) -> String {
    let steps = s.history().map_or(0, |history| history.undo_len());
    run(s, id, params);
    assert!(s.history().map_or(0, |history| history.undo_len()) > steps, "{id} made no step");
    s.history().and_then(|history| history.next_undo_label()).unwrap_or_default().to_owned()
}

/// Runs `id` and answers the new shape's `ID`.
fn made(s: &mut Session, id: &str, params: Value) -> u64 {
    run(s, id, params)["id"].as_u64().unwrap_or_else(|| panic!("{id} made no shape"))
}

fn rectangle(s: &mut Session, x: f64, y: f64) -> u64 {
    made(s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": y}))
}

fn line(s: &mut Session, from: (f64, f64), to: (f64, f64)) -> u64 {
    made(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[from.0, from.1], [to.0, to.1]]}))
}

/// Two rectangles apart.
fn two_rectangles() -> (Session, u64, u64) {
    let mut s = blank_session();
    let (a, b) = (rectangle(&mut s, 2.0, 4.0), rectangle(&mut s, 6.0, 4.0));
    (s, a, b)
}

#[test]
fn several_shapes_dragged_or_nudged_are_move_objects_and_one_dragged_is_move_object() {
    let (mut s, a, b) = two_rectangles();
    assert_eq!(named(&mut s, "shape.move", json!({"ids": [a, b], "dx": 0.5, "dy": 0.0})), "Move Objects", "several dragged");
    assert_eq!(named(&mut s, "shape.move", json!({"ids": [a, b], "dx": 0.1, "dy": 0.0, "keys": true})), "Move Objects", "an arrow key on several");
    assert_eq!(named(&mut s, "shape.move", json!({"ids": [a], "dx": 0.5, "dy": 0.0})), "Move Object", "one dragged");
    assert_eq!(named(&mut s, "shape.move", json!({"ids": [a], "dx": 0.1, "dy": 0.0, "keys": true})), "Move Objects", "an arrow key on one");
}

#[test]
fn a_resize_of_one_shape_is_size_object_and_of_several_size_objects() {
    let (mut s, a, b) = two_rectangles();
    assert_eq!(named(&mut s, "shape.resize", json!({"id": a, "x": 1.0, "y": 3.5, "width": 2.0, "height": 1.0})), "Size Object", "one");
    assert_eq!(named(&mut s, "shape.resize", json!({"ids": [a, b], "x": 1.0, "y": 3.0, "width": 7.0, "height": 2.0})), "Size Objects", "several");
}

#[test]
fn a_turn_is_rotate_shape_unless_the_call_names_it() {
    let (mut s, a, b) = two_rectangles();
    assert_eq!(named(&mut s, "shape.rotate", json!({"ids": [a], "angle": 30})), "Rotate Shape", "to an angle");
    assert_eq!(named(&mut s, "shape.rotate", json!({"ids": [a, b], "by": 45, "about": {"x": 4, "y": 4}})), "Rotate Shape", "several about a point");
    assert_eq!(named(&mut s, "shape.rotate", json!({"ids": [a], "by": 90})), "Rotate Shape", "a quarter turn");
    assert_eq!(
        named(&mut s, "shape.rotate", json!({"ids": [a], "angle": 10, "label": "Size & Position 2-D"})),
        "Size & Position 2-D",
        "the caller's name"
    );
}

#[test]
fn size_and_position_is_named_by_the_kind_of_the_shapes() {
    let (mut s, a, _) = two_rectangles();
    let drawn = line(&mut s, (1.0, 1.0), (3.0, 1.0));
    assert_eq!(named(&mut s, "shape.place", json!({"ids": [a], "x": 3.0})), "Size & Position 2-D", "a rectangle");
    assert_eq!(named(&mut s, "shape.place", json!({"ids": [drawn], "x": 2.5})), "Size & Position 1-D", "a line");
    assert_eq!(named(&mut s, "shape.place", json!({"ids": [a, drawn], "x": 4.0})), "Size & Position", "both");
    assert_eq!(named(&mut s, "shape.size", json!({"ids": [a], "width": 2.25})), "Size & Position 2-D", "a width");
    assert_eq!(named(&mut s, "shape.size", json!({"ids": [a], "height": 1.75})), "Size & Position 2-D", "a height");
    assert_eq!(named(&mut s, "shape.set_end", json!({"id": drawn, "end": "begin", "x": 1.5})), "Size & Position 1-D", "an end typed");
    assert_eq!(named(&mut s, "shape.set_length", json!({"id": drawn, "length": 3.0})), "Size & Position 1-D", "a length typed");
}

#[test]
fn a_connector_drawn_is_drop_on_page_and_its_end_moved_is_size_object() {
    let (mut s, a, b) = two_rectangles();
    let connector = run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}))["id"].as_u64().unwrap();
    assert_eq!(s.history().and_then(|history| history.next_undo_label()), Some("Drop On Page"), "a connector drawn");
    let free = json!({"id": connector, "end": "end", "target": {"x": 9.0, "y": 1.0}});
    assert_eq!(named(&mut s, "connector.reconnect", free), "Size Object", "its end onto empty paper");
}

#[test]
fn ungroup_of_one_group_or_of_several_is_ungroup() {
    let mut s = blank_session();
    let ids: Vec<u64> = (0..4).map(|n| rectangle(&mut s, 1.5 + f64::from(n) * 2.0, 4.0)).collect();
    let first = made(&mut s, "shape.group", json!({"ids": [ids[0], ids[1]]}));
    let second = made(&mut s, "shape.group", json!({"ids": [ids[2], ids[3]]}));
    assert_eq!(named(&mut s, "shape.ungroup", json!({"ids": [first, second]})), "Ungroup", "two groups");
    let again = made(&mut s, "shape.group", json!({"ids": [ids[0], ids[1]]}));
    assert_eq!(named(&mut s, "shape.ungroup", json!({"ids": [again]})), "Ungroup", "one group");
}

#[test]
fn insert_container_is_drop_container_with_and_without_shapes_selected() {
    let mut s = blank_session();
    assert_eq!(named(&mut s, "container.add", json!({"x": 4, "y": 4})), "Drop Container", "nothing selected");
    let inside = rectangle(&mut s, 8.0, 4.0);
    assert_eq!(named(&mut s, "container.add", json!({"ids": [inside]})), "Drop Container", "with shapes");
}

#[test]
fn each_drawing_tool_names_what_it_draws() {
    let mut s = blank_session();
    let draw = |s: &mut Session, params: Value| named(s, "shape.draw", params);
    assert_eq!(draw(&mut s, json!({"page": 1, "tool": "rectangle", "points": [[1, 1], [2, 2]]})), "Add Rectangle");
    assert_eq!(draw(&mut s, json!({"page": 1, "tool": "ellipse", "points": [[3, 1], [4, 2]]})), "Add Oval");
    assert_eq!(draw(&mut s, json!({"page": 1, "tool": "ellipse", "points": [[3, 3], [4, 3.6]], "shift": true})), "Add Oval", "a circle");
    assert_eq!(draw(&mut s, json!({"page": 1, "tool": "line", "points": [[5, 1], [7, 2]]})), "Add 1-D Shape");
    assert_eq!(draw(&mut s, json!({"page": 1, "tool": "arc", "points": [[5, 3], [7, 4]]})), "Add 1-D Shape");
    assert_eq!(draw(&mut s, json!({"page": 1, "tool": "pencil", "points": [[8, 1], [9, 2]]})), "Add 1-D Shape");
    assert_eq!(
        draw(&mut s, json!({"page": 1, "tool": "freeform", "points": [[1, 5], [2, 6], [3, 5.5], [4, 6.5]]})),
        "Draw Shape",
        "a stroke with two ends"
    );
    let closed = json!({"page": 1, "tool": "freeform", "points": [[5, 5], [6, 6], [7, 5.5], [6, 4.5]], "close": true});
    assert_eq!(draw(&mut s, closed), "Draw Shape", "a closed stroke");
}

/// A second segment from a line's end, and its inner corner moved.
#[test]
fn a_line_that_goes_on_is_add_segment_and_its_corner_moved_is_edit_segment() {
    let mut s = blank_session();
    let drawn = line(&mut s, (1.0, 1.0), (3.0, 1.0));
    let more = json!({"page": 1, "tool": "line", "points": [[3.0, 1.0], [4.0, 3.0]], "continue": drawn});
    assert_eq!(named(&mut s, "shape.draw", more), "Add Segment");
    let corner = json!({"id": drawn, "section": 0, "row": 2, "x": 3.0, "y": 0.5});
    assert_eq!(named(&mut s, "shape.vertex_move", corner), "Edit Segment");
}
