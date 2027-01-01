//! A shape dropped from a stencil near the middle of a page that holds no other shape or guide takes the page's middle on each axis whose middle is
//! within the Extensions strength, with no line and no mark of that axis; the other axis keeps what the grid, the ruler and the margins give it.
//! It needs Snap and the dynamic grid, and it is for a drop, not for a move. A guide on the page counts as something on the page; background shapes do not.

use diacraft_engine::Session;
use diacraft_engine::snap::box_of;
use serde_json::json;

use crate::{blank_session, run};

/// The middle of the blank US letter landscape page, in paper inches.
const MIDDLE: (f64, f64) = (5.5, 4.25);
/// One screen pixel at 100% zoom, in paper inches.
const PIXEL: f64 = 1.0 / 96.0;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// The grid and the ruler off, so that only the dynamic grid and the page's middle pull.
fn no_grid(s: &mut Session) {
    run(s, "snap.set", json!({"grid": false, "ruler": false}));
}

/// The middle of the box of shape `id`, in paper inches.
fn middle_of(s: &Session, id: u32) -> (f64, f64) {
    let b = box_of(s.document().unwrap(), 1, &[id]).unwrap();
    ((b.x0 + b.x1) / 2.0, (b.y0 + b.y1) / 2.0)
}

/// The `ID` of a drop's answer.
fn id_of(r: &serde_json::Value) -> u32 {
    u32::try_from(r["id"].as_u64().unwrap()).unwrap()
}

#[test]
fn a_dropped_shape_five_or_twelve_pixels_off_the_middle_of_an_empty_page_lands_in_the_middle_with_no_line() {
    for off in [5.0_f64, 12.0] {
        for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
            let mut s = blank_session();
            no_grid(&mut s);
            let at = (MIDDLE.0 + sx * off * PIXEL, MIDDLE.1 + sy * off * PIXEL);
            let r = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": at.0, "y": at.1, "snap": {"zoom": 96.0}}));
            let got = middle_of(&s, id_of(&r));
            assert!(near(got.0, MIDDLE.0) && near(got.1, MIDDLE.1), "off {off} at {at:?}: {got:?} is not the middle in {r}");
            assert_eq!(r["snap"]["hits"], json!([]), "off {off} at {at:?}: no line is named: {r}");
            assert_eq!(r["snap"]["marks"], json!([]), "off {off} at {at:?}: no mark is named: {r}");
            assert_eq!(r["snap"]["holds"], json!([]), "off {off} at {at:?}: no hold is named: {r}");
        }
    }
}

#[test]
fn a_dropped_shape_off_the_middle_with_one_rectangle_on_the_page_is_not_pulled_to_the_middle() {
    let mut s = blank_session();
    no_grid(&mut s);
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 1.0, "y": 1.0}));
    let at = (MIDDLE.0 + 5.0 * PIXEL, MIDDLE.1 + 5.0 * PIXEL);
    let r = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": at.0, "y": at.1, "snap": {"zoom": 96.0}}));
    let got = middle_of(&s, id_of(&r));
    assert!(near(got.0, at.0) && near(got.1, at.1), "one other shape: it stays by the pointer: {got:?} against {at:?} in {r}");
    assert!(!(near(got.0, MIDDLE.0) && near(got.1, MIDDLE.1)), "one other shape: it is not in the middle: {got:?} in {r}");
}

#[test]
fn a_dropped_shape_five_pixels_left_and_two_hundred_above_the_middle_takes_only_the_middle_across_with_the_grid_off() {
    let mut s = blank_session();
    no_grid(&mut s);
    let at = (MIDDLE.0 - 5.0 * PIXEL, MIDDLE.1 + 200.0 * PIXEL);
    let r = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": at.0, "y": at.1, "snap": {"zoom": 96.0}}));
    let got = middle_of(&s, id_of(&r));
    assert!(near(got.0, MIDDLE.0), "across takes the middle: {got:?} in {r}");
    assert!(near(got.1, at.1), "up and down keeps its height: {got:?} against {at:?} in {r}");
    assert_eq!(r["snap"]["hits"], json!([]), "no line is named on the axis taken, and no other axis snapped: {r}");
    assert_eq!(r["snap"]["marks"], json!([]), "no mark is named: {r}");
}

#[test]
fn a_dropped_shape_five_pixels_left_and_two_hundred_above_the_middle_keeps_the_grids_line_up_and_down() {
    let mut s = blank_session();
    run(&mut s, "snap.set", json!({"ruler": false}));
    let at = (MIDDLE.0 - 5.0 * PIXEL, MIDDLE.1 + 200.0 * PIXEL);
    let r = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": at.0, "y": at.1, "snap": {"zoom": 96.0}}));
    let got = middle_of(&s, id_of(&r));
    assert!(near(got.0, MIDDLE.0), "across takes the middle: {got:?} in {r}");
    assert!(near(got.1, 6.375), "up and down goes to the grid's line: {got:?} in {r}");
    let hits = r["snap"]["hits"].as_array().expect("hits are an array");
    let marks = r["snap"]["marks"].as_array().expect("marks are an array");
    assert!(hits.iter().all(|h| h["axis"] != json!("x")), "no hit of the axis taken: {r}");
    assert!(marks.iter().all(|m| m["axis"] != json!("x")), "no mark of the axis taken: {r}");
    assert!(hits.iter().any(|h| h["axis"] == json!("y") && h["target"] == json!("grid")), "the grid's hit up and down stays: {r}");
    assert!(marks.iter().any(|m| m["axis"] == json!("y") && m["mark"] == json!("line")), "the grid's line up and down stays: {r}");
}

#[test]
fn a_dropped_shape_off_the_middle_is_not_pulled_when_the_dynamic_grid_is_off() {
    let mut s = blank_session();
    run(&mut s, "snap.set", json!({"grid": false, "ruler": false, "dynamic_grid": false}));
    let at = (MIDDLE.0 + 5.0 * PIXEL, MIDDLE.1 + 5.0 * PIXEL);
    let r = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": at.0, "y": at.1, "snap": {"zoom": 96.0}}));
    let got = middle_of(&s, id_of(&r));
    assert!(near(got.0, at.0) && near(got.1, at.1), "the dynamic grid off: it stays: {got:?} against {at:?} in {r}");
    assert!(!(near(got.0, MIDDLE.0) && near(got.1, MIDDLE.1)), "the dynamic grid off: it is not in the middle: {got:?} in {r}");
}

#[test]
fn a_moved_shape_off_the_middle_of_a_page_it_is_alone_on_is_not_pulled_to_the_middle() {
    let mut s = blank_session();
    no_grid(&mut s);
    let dropped = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}));
    let id = id_of(&dropped);
    let before = middle_of(&s, id);
    let at = (MIDDLE.0 + 5.0 * PIXEL, MIDDLE.1 + 5.0 * PIXEL);
    let moved = run(&mut s, "shape.move", json!({"ids": [id], "page": 1, "dx": at.0 - before.0, "dy": at.1 - before.1, "snap": {"zoom": 96.0}}));
    let got = middle_of(&s, id);
    assert!(near(got.0, at.0) && near(got.1, at.1), "a move is not a drop: it stays: {got:?} against {at:?} in {moved}");
    assert!(!(near(got.0, MIDDLE.0) && near(got.1, MIDDLE.1)), "a move is not a drop: it is not in the middle: {got:?} in {moved}");
}

#[test]
fn a_page_with_one_upright_guide_is_not_pulled_to_the_middle() {
    let mut s = blank_session();
    no_grid(&mut s);
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 1.0}));
    let at = (MIDDLE.0 + 5.0 * PIXEL, MIDDLE.1 + 5.0 * PIXEL);
    let r = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": at.0, "y": at.1, "snap": {"zoom": 96.0}}));
    let got = middle_of(&s, id_of(&r));
    assert!(near(got.0, at.0) && near(got.1, at.1), "a guide counts as something on the page: {got:?} against {at:?} in {r}");
    assert!(!(near(got.0, MIDDLE.0) && near(got.1, MIDDLE.1)), "a guide on the page: not in the middle: {got:?} in {r}");
}

#[test]
fn a_shapes_background_page_does_not_keep_an_empty_page_from_pulling_a_drop_to_its_middle() {
    let mut s = blank_session();
    no_grid(&mut s);
    let back = u32::try_from(run(&mut s, "page.add", json!({"name": "Back", "background": true}))["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": back, "x": 1.0, "y": 1.0}));
    run(&mut s, "page.background", json!({"page": 1, "background": back}));
    let at = (MIDDLE.0 + 5.0 * PIXEL, MIDDLE.1 + 5.0 * PIXEL);
    let r = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": at.0, "y": at.1, "snap": {"zoom": 96.0}}));
    let got = middle_of(&s, id_of(&r));
    assert!(near(got.0, MIDDLE.0) && near(got.1, MIDDLE.1), "background shapes do not count: {got:?} is not the middle in {r}");
    assert_eq!(r["snap"]["hits"], json!([]), "no line is named: {r}");
    assert_eq!(r["snap"]["marks"], json!([]), "no mark is named: {r}");
}
