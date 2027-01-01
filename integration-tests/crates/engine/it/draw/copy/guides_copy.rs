//! Guides named by Copy, Cut, Paste and Duplicate with shapes (`docs/commands/clipboard.md`).

use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

/// The left side and the bottom of a shape of `page`.
fn corner(s: &Session, page: u32, id: u32) -> (f64, f64) {
    let c = shape_corners(doc(s), page, id).unwrap();
    (c.iter().map(|p| p.0).fold(f64::INFINITY, f64::min), c.iter().map(|p| p.1).fold(f64::INFINITY, f64::min))
}

fn lines(s: &mut Session, page: u32) -> Vec<f64> {
    let answer = run(s, "guide.list", json!({"page": page}));
    answer["guides"].as_array().unwrap().iter().map(|g| g["at"].as_f64().unwrap()).collect()
}

fn made(answer: &Value) -> Vec<u32> {
    answer["ids"].as_array().unwrap().iter().filter_map(Value::as_u64).map(|n| u32::try_from(n).unwrap()).collect()
}

/// A rectangle and an upright guide at x 6.
fn a_shape_and_a_guide() -> (Session, u32, u32) {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 2.0, 4.0);
    let guide = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 6.0})));
    (s, shape, guide)
}

#[test]
fn a_paste_makes_a_second_guide_by_the_step_of_the_shapes_and_at_a_point_the_shapes_stand_there() {
    let (mut s, shape, guide) = a_shape_and_a_guide();
    let was = corner(&s, 1, shape);
    run(&mut s, "edit.copy", json!({"ids": [shape, guide]}));
    let pasted = made(&run(&mut s, "edit.paste", json!({})));
    let step = corner(&s, 1, pasted[0]).0 - was.0;
    let at = lines(&mut s, 1);
    assert!(at.len() == 2 && near(at[1], 6.0 + step), "{step} {at:?}");
    let there = made(&run(&mut s, "edit.paste", json!({"x": 4.0, "y": 4.0})));
    let width = 2.0 * (2.0 - was.0);
    assert!(near(corner(&s, 1, there[0]).0, 4.0 - width / 2.0), "the guide is no part of the box placed: {:?}", corner(&s, 1, there[0]));
    check_session(&s).unwrap();
}

#[test]
fn a_paste_on_another_page_brings_the_guide_along() {
    let (mut s, shape, guide) = a_shape_and_a_guide();
    run(&mut s, "edit.copy", json!({"ids": [shape, guide]}));
    let second = id_of(&run(&mut s, "page.add", json!({"name": "Second"})));
    run(&mut s, "edit.paste", json!({"page": second}));
    assert_eq!(lines(&mut s, second), [6.0]);
    check_session(&s).unwrap();
}

#[test]
fn cut_takes_the_guide_away_and_lets_a_shape_that_stays_go_where_it_is() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 4.0);
    let b = drop_shape(&mut s, "rectangle", 5.0, 6.0);
    let answer = run(&mut s, "shape.align_shapes", json!({"ids": [a, b], "horizontal": "left", "guide": true}));
    let guide = u32::try_from(answer["guides"][0].as_u64().unwrap()).unwrap();
    let was = corner(&s, 1, b);
    run(&mut s, "edit.cut", json!({"ids": [a, guide]}));
    assert!(lines(&mut s, 1).is_empty(), "the guide is cut");
    let now = corner(&s, 1, b);
    assert!(near(now.0, was.0) && near(now.1, was.1), "the shape it held stays: {now:?}");
    check_session(&s).unwrap();
}

#[test]
fn duplicate_makes_a_second_guide_point_by_the_offset() {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 2.0, 4.0);
    let point = id_of(&run(&mut s, "guide.add", json!({"page": 1, "x": 5.0, "y": 5.0})));
    run(&mut s, "shape.duplicate", json!({"ids": [shape, point], "dx": 1.0, "dy": -0.5}));
    let points = run(&mut s, "guide.list", json!({"page": 1}))["points"].clone();
    let second = &points[1];
    assert!(near(second["x"].as_f64().unwrap(), 6.0) && near(second["y"].as_f64().unwrap(), 4.5), "{points}");
    check_session(&s).unwrap();
}
