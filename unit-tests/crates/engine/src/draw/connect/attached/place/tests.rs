use serde_json::{Value, json};

use super::*;
use crate::Session;

/// How far off the outline is still on it here, in paper inches.
const REACH: f64 = 0.1;

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let told = run(s, "shape.drop", json!({"master": master, "stencil": "bpmn", "page": 1, "x": x, "y": y}));
    u32::try_from(told["id"].as_u64().unwrap()).unwrap()
}

fn new_drawing() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    s
}

/// The left, bottom, right and top of a shape that is not turned, in paper inches.
fn sides_of(s: &Session, id: u32) -> [f64; 4] {
    let doc = s.document().unwrap();
    let (reader, sheet) = (Reader::new(doc), SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap()));
    let k = reader.units_per_inch(1);
    let number = |name: &str| reader.number(&sheet, name) / k;
    let (x, y, w, h) = (number("PinX"), number("PinY"), number("Width"), number("Height"));
    [x - w / 2.0, y - h / 2.0, x + w / 2.0, y + h / 2.0]
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6
}

#[test]
fn a_middle_on_a_side_is_pulled_to_it_and_one_past_the_reach_is_not() {
    let mut s = new_drawing();
    let task = drop_at(&mut s, "bpmn.task", 4.0, 5.0);
    let [left, bottom, right, top] = sides_of(&s, task);
    let doc = s.document().unwrap();
    let at = attach_place(doc, 1, (left + 0.3, bottom - 0.03), REACH).expect("on the bottom");
    assert_eq!((at.activity, at.edge), (task, Side::Bottom));
    assert!((at.along - 0.3).abs() < 1e-6, "{at:?}");
    assert!(near(at.at, (left + 0.3, bottom)), "{at:?}");
    assert!(near(at.ends[0], (left, bottom)) && near(at.ends[1], (right, bottom)), "{at:?}");
    let side = attach_place(doc, 1, (right + 0.02, top - 0.2), REACH).expect("on the right");
    assert_eq!((side.edge, near(side.at, (right, top - 0.2))), (Side::Right, true), "{side:?}");
    assert_eq!(attach_place(doc, 1, (left + 0.3, bottom - 0.3), REACH), None, "too far");
}

#[test]
fn the_front_activity_answers_and_a_shape_that_is_no_activity_and_a_locked_layer_do_not() {
    let mut s = new_drawing();
    let first = drop_at(&mut s, "bpmn.task", 4.0, 5.0);
    let second = drop_at(&mut s, "bpmn.task", 4.0, 5.0);
    let [left, bottom, ..] = sides_of(&s, second);
    let on = (left + 0.3, bottom);
    assert_eq!(attach_place(s.document().unwrap(), 1, on, REACH).map(|at| at.activity), Some(second), "of {first} and {second} the front one");
    run(&mut s, "layer.add", json!({"name": "Held"}));
    run(&mut s, "layer.assign", json!({"ids": [second], "layers": ["Held"]}));
    run(&mut s, "layer.set", json!({"layer": "Held", "lock": true}));
    assert_eq!(attach_place(s.document().unwrap(), 1, on, REACH).map(|at| at.activity), Some(first), "the one behind answers");
    let mut gateway_only = new_drawing();
    let gateway = drop_at(&mut gateway_only, "bpmn.gateway", 4.0, 5.0);
    let [left, bottom, right, _] = sides_of(&gateway_only, gateway);
    assert_eq!(attach_place(gateway_only.document().unwrap(), 1, ((left + right) / 2.0, bottom), REACH), None, "a gateway takes no event");
}
