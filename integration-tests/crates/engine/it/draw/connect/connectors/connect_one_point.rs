//! A connector whose two ends name one connection point of one shape has no length and no arrowhead, so `connector.add` and `connector.reconnect` refuse it in words and change nothing.
//! A loop is made between two different points of a shape, or with no point named.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::connect::connectors::connect_whole::end_at;
use crate::draw::shapes::edit::{doc, id_of};
use crate::support::stencil_box::stencil_box;
use crate::{blank_session, run, snapshot};

/// A page with two rectangles of the stencil, 2 by 1 inch, shapes 1 and 2, each with its connection points: 0 bottom, 1 right, 2 top, 3 left and 4 the centre.
fn two_boxes() -> Session {
    let mut s = blank_session();
    for corners in [[[1.0, 1.0], [3.0, 2.0]], [[5.0, 1.0], [7.0, 2.0]]] {
        stencil_box(&mut s, corners);
    }
    s
}

fn add(s: &mut Session, from: Value, to: Value) -> Result<Value, String> {
    s.execute("connector.add", &json!({"page": 1, "from": from, "to": to})).map_err(|e| e.to_string())
}

fn points(made: &Value) -> [u64; 2] {
    ["begin", "end"].map(|end| made[end]["point"].as_u64().unwrap())
}

#[test]
fn a_connector_with_both_ends_at_one_point_is_refused_and_nothing_changes() {
    let mut s = two_boxes();
    let before = snapshot(&s);
    let refusal = add(&mut s, json!({"id": 1, "point": 1}), json!({"id": 1, "point": 1})).unwrap_err();
    assert!(refusal.contains("connection point 1 of shape 1") && refusal.contains("no length"), "{refusal}");
    assert_eq!(snapshot(&s), before);
}

#[test]
fn two_different_points_of_one_shape_make_a_loop() {
    let mut s = two_boxes();
    let made = add(&mut s, json!({"id": 1, "point": 1}), json!({"id": 1, "point": 2})).unwrap();
    assert_eq!(points(&made), [1, 2]);
}

#[test]
fn a_shape_named_twice_with_no_point_makes_a_loop_between_two_points() {
    let mut s = two_boxes();
    let made = add(&mut s, json!({"id": 2}), json!({"id": 2})).unwrap();
    // Each end is glued to the whole of the shape and has a place of its own: the middle of the right side and the middle of the top.
    let whole = json!({"id": 2, "point": null});
    assert_eq!((&made["begin"], &made["end"]), (&whole, &whole));
    let loop_ends = [true, false].map(|begin| end_at(doc(&s), id_of(&made), begin));
    assert_eq!(loop_ends, [(7.0, 1.5), (6.0, 2.0)]);
}

#[test]
fn a_point_named_on_one_end_only_makes_a_loop_that_leaves_the_point_free() {
    let mut s = two_boxes();
    let made = add(&mut s, json!({"id": 1, "point": 1}), json!({"id": 1})).unwrap();
    // The end glued to the whole of the shape takes the next side from the point the begin is at.
    assert_eq!((&made["begin"], &made["end"]), (&json!({"id": 1, "point": 1}), &json!({"id": 1, "point": null})));
    let loop_ends = [true, false].map(|begin| end_at(doc(&s), id_of(&made), begin));
    assert_eq!(loop_ends, [(3.0, 1.5), (2.0, 2.0)]);
}

#[test]
fn the_same_point_number_on_two_shapes_is_no_loop() {
    let mut s = two_boxes();
    let made = add(&mut s, json!({"id": 1, "point": 1}), json!({"id": 2, "point": 1})).unwrap();
    assert_eq!(points(&made), [1, 1]);
}

#[test]
fn an_end_moved_onto_the_point_the_other_end_is_at_is_refused_and_nothing_changes() {
    let mut s = two_boxes();
    let made = add(&mut s, json!({"id": 1, "point": 1}), json!({"id": 2, "point": 3})).unwrap();
    let id = made["id"].as_u64().unwrap();
    let before = snapshot(&s);
    let end_onto_begin = s.execute("connector.reconnect", &json!({"id": id, "end": "end", "target": {"id": 1, "point": 1}})).unwrap_err().to_string();
    assert!(end_onto_begin.contains("connection point 1 of shape 1") && end_onto_begin.contains("no length"), "{end_onto_begin}");
    let begin_onto_end =
        s.execute("connector.reconnect", &json!({"id": id, "end": "begin", "target": {"id": 2, "point": 3}})).unwrap_err().to_string();
    assert!(begin_onto_end.contains("connection point 3 of shape 2"), "{begin_onto_end}");
    assert_eq!(snapshot(&s), before);
}

#[test]
fn an_end_moved_to_another_point_of_the_shape_the_other_end_is_at_makes_a_loop() {
    let mut s = two_boxes();
    let made = add(&mut s, json!({"id": 1, "point": 1}), json!({"id": 2, "point": 3})).unwrap();
    let id = made["id"].as_u64().unwrap();
    let moved = run(&mut s, "connector.reconnect", json!({"id": id, "end": "end", "target": {"id": 1, "point": 2}}));
    assert_eq!(points(&moved), [1, 2]);
}
