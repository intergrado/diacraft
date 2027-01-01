//! What makes a page a BPMN page, and that a kept answer is left when the page is written.

use std::sync::Arc;

use serde_json::{Value, json};

use super::*;
use crate::Session;
use crate::validate::rule_sets::bpmn::bpmn;

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn blank() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    s
}

fn drop_on_page(s: &mut Session, master: &str, x: f64) -> u32 {
    let made = run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": 3}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

fn is_bpmn(s: &Session) -> bool {
    is_bpmn_page(s.document().unwrap(), 1)
}

fn kept_answers() -> usize {
    ANSWERS.with_borrow(Vec::len)
}

#[test]
fn a_page_with_a_bpmn_element_is_a_bpmn_page_and_one_without_is_not() {
    let mut s = blank();
    assert!(!is_bpmn(&s));
    drop_on_page(&mut s, "rectangle", 2.0);
    assert!(!is_bpmn(&s), "a plain shape is no element");
    let task = drop_on_page(&mut s, "bpmn.task", 4.0);
    assert!(is_bpmn(&s), "the answer follows the written page");
    run(&mut s, "shape.delete", json!({"page": 1, "ids": [task]}));
    assert!(!is_bpmn(&s));
}

#[test]
fn an_element_inside_a_group_is_found() {
    let mut s = blank();
    let other = drop_on_page(&mut s, "rectangle", 2.0);
    let task = drop_on_page(&mut s, "bpmn.task", 4.0);
    run(&mut s, "shape.group", json!({"page": 1, "ids": [other, task]}));
    assert!(is_bpmn(&s));
}

#[test]
fn one_version_of_a_page_is_walked_once() {
    let mut s = blank();
    drop_on_page(&mut s, "bpmn.task", 2.0);
    ANSWERS.with_borrow_mut(Vec::clear);
    assert!(is_bpmn(&s));
    assert!(is_bpmn(&s));
    assert_eq!(kept_answers(), 1);
    drop_on_page(&mut s, "bpmn.task", 4.0);
    assert!(is_bpmn(&s));
    assert!(kept_answers() <= 2, "an answer whose page is gone is dropped");
}

#[test]
fn a_drawing_with_the_rule_set_has_bpmn_pages_with_no_element_on_them() {
    let mut s = blank();
    s.edit("Import Rules", |doc| {
        Arc::make_mut(&mut doc.validation).import_rule_set(bpmn()).unwrap();
        Ok(())
    })
    .unwrap();
    ANSWERS.with_borrow_mut(Vec::clear);
    assert!(is_bpmn(&s));
    assert_eq!(kept_answers(), 0, "no page is walked");
    assert!(!is_bpmn_page(s.document().unwrap(), 9), "a page that is not there");
}

/// Drops `masters`, makes them one master of one's own, deletes them, and drops that master. → whether the page was a BPMN page between, and is after.
fn own_master_of(s: &mut Session, masters: [&str; 2]) -> (bool, bool) {
    let shapes = [drop_on_page(s, masters[0], 2.0), drop_on_page(s, masters[1], 5.0)];
    let made = run(s, "master.from_shapes", json!({"page": 1, "shapes": shapes, "name": "Pair"}));
    run(s, "shape.delete", json!({"page": 1, "ids": shapes}));
    let between = is_bpmn(s);
    run(s, "shape.drop", json!({"master": made["id"], "stencil": "document", "page": 1, "x": 3, "y": 3}));
    (between, is_bpmn(s))
}

#[test]
fn a_master_of_ones_own_that_holds_bpmn_shapes_makes_a_bpmn_page() {
    assert_eq!(own_master_of(&mut blank(), ["bpmn.task", "bpmn.start-event"]), (false, true));
}

#[test]
fn a_master_of_ones_own_of_two_plain_rectangles_makes_none() {
    assert_eq!(own_master_of(&mut blank(), ["rectangle", "rectangle"]), (false, false));
}

/// A connector between two plain shapes asks the two shapes and no more: a page of any size is not walked for it.
#[test]
fn a_connector_between_plain_shapes_walks_no_page() {
    let mut s = blank();
    let (from, to) = (drop_on_page(&mut s, "rectangle", 2.0), drop_on_page(&mut s, "rectangle", 6.0));
    ANSWERS.with_borrow_mut(Vec::clear);
    let drawn = run(&mut s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}, "context": "tool"}));
    assert_eq!(drawn["flow"], Value::Null);
    run(&mut s, "connector.autoconnect", json!({"from": from, "direction": "down"}));
    assert_eq!(kept_answers(), 0);
}

/// A new BPMN drawing holds the rule set, so its page is a BPMN page with nothing on it.
#[test]
fn a_new_bpmn_drawing_with_everything_deleted_has_a_bpmn_page() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "bpmn_diagram", "units": "us"}));
    let shapes = |s: &Session| -> Vec<u32> { s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect() };
    // The frame of the pool takes the lane along.
    let frame = shapes(&s)[0];
    run(&mut s, "shape.delete", json!({"page": 1, "ids": [frame]}));
    assert!(shapes(&s).is_empty());
    assert!(is_bpmn(&s));
}
