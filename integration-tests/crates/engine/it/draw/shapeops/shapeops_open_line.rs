//! A filled rectangle and an open line across it (`docs/commands/draw.md`): Combine keeps both, the
//! rectangle filled; Join keeps both, nothing filled; Subtract, the rectangle first, takes nothing away for the line, which goes. Numbers are inches on
//! a page of the default scale.

use diacraft_doc::{Cell, Document, Owner, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::{Op, check_shape_ops};
use serde_json::json;

use crate::draw::shapeops::shapeops::{
    Build, area, assert_near, assert_points, assert_unchanged, doc, error_of, flag_of, ids, line, local, made, num, rect, row_types, section_count,
    session_with, top,
};
use crate::draw::shapeops::shapeops_cases::{id_of, instance, text_of};
use crate::draw::shapeops::shapeops_join::section_on_page;
use crate::{blank_session, run, snapshot};

const SQUARE: [(f64, f64); 4] = [(2.0, 2.0), (4.0, 2.0), (4.0, 4.0), (2.0, 4.0)];
const ACROSS: [(f64, f64); 2] = [(1.0, 3.0), (5.0, 3.0)];

fn value(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

/// The rectangle (2, 2)-(4, 4) with the words "A", and the line from (1, 3) to (5, 3) with the words "L".
fn rectangle_and_line() -> Session {
    let a = rect(1, (2.0, 2.0, 4.0, 4.0)).cell("FillForegnd", value("#FF0000")).text("A").build();
    let l = line(2, ACROSS[0], ACROSS[1]).text("L").build();
    session_with(vec![a, l])
}

/// The shape `id` is the rectangle's area, filled, with the first shape's words.
fn assert_the_rectangle(d: &Document, id: u32) {
    for (cell, want) in [("PinX", 3.0), ("PinY", 3.0), ("Width", 2.0), ("Height", 2.0)] {
        assert_near(cell, num(d, id, cell), want);
    }
    assert_eq!(section_count(d, id), 1);
    assert_near("area", area(d, id), 4.0);
    assert_eq!(flag_of(d, id, 0, "NoFill"), 0.0, "it is filled");
    assert_eq!(local(d, id, "FillForegnd").and_then(|(_, v)| v).as_deref(), Some("#FF0000"));
    assert_eq!(text_of(d, id).as_deref(), Some("A"), "the first shape's words, and the line's are gone");
}

#[test]
fn combine_keeps_the_filled_rectangle_and_the_whole_open_line() {
    let mut s = rectangle_and_line();
    let new = made(&run(&mut s, "shape.combine", json!({"ids": [1, 2]})));
    let d = doc(&s);
    assert_eq!(section_count(d, new), 2);
    assert_points("the rectangle", &section_on_page(d, new, 0), &SQUARE);
    assert_eq!(flag_of(d, new, 0, "NoFill"), 0.0, "the closed outline is filled");
    assert_points("the line, whole", &section_on_page(d, new, 1), &ACROSS);
    assert_eq!(flag_of(d, new, 1, "NoFill"), 1.0, "the open path is not");
}

#[test]
fn join_keeps_the_closed_outline_and_the_whole_open_line_and_fills_nothing() {
    let mut s = rectangle_and_line();
    let new = made(&run(&mut s, "shape.join", json!({"ids": [1, 2]})));
    let d = doc(&s);
    assert_eq!(section_count(d, new), 2);
    assert_points("the outline", &section_on_page(d, new, 0), &SQUARE);
    assert_eq!(row_types(d, new, 0).len(), 5, "closed: four segments, the last back to the start");
    assert_points("the line, whole", &section_on_page(d, new, 1), &ACROSS);
    for section in [0, 1] {
        assert_eq!(flag_of(d, new, section, "NoFill"), 1.0, "section {section} is not filled");
    }
}

#[test]
fn subtract_with_the_rectangle_first_leaves_the_filled_rectangle_and_the_line_is_gone() {
    let mut s = rectangle_and_line();
    let before = snapshot(&s);
    assert_eq!(check_shape_ops(doc(&s), 1, Op::Subtract, &[1, 2]), Ok(()));
    let result = run(&mut s, "shape.subtract", json!({"ids": [1, 2]}));
    let new = made(&result);
    assert_eq!(ids(&result, "deleted"), [1, 2]);
    let d = doc(&s);
    assert_eq!(top(d), [new]);
    assert!(new != 1 && new != 2, "a new shape, as Subtract of one shape makes");
    assert_the_rectangle(d, new);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), before.document.as_ref().unwrap(), "one step");
}

#[test]
fn what_has_no_fill_area_takes_nothing_away_while_the_others_are_cut_out() {
    // A hole, a line, a bent open path and an outline that only strokes, all over the rectangle.
    let a = rect(1, (0.0, 0.0, 4.0, 4.0)).build();
    let hole = rect(2, (1.0, 1.0, 2.0, 2.0)).build();
    let l = line(3, (-1.0, 3.0), (5.0, 3.0)).build();
    let bent = Build::new(4, 2.0, 2.0).pin(3.0, 2.0).section(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0)], false, true).build();
    let outline = Build::new(5, 1.0, 1.0).pin(3.0, 1.0).section(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], true, true).build();
    let mut s = session_with(vec![a, hole, l, bent, outline]);
    let result = run(&mut s, "shape.subtract", json!({"ids": [1, 2, 3, 4, 5]}));
    let new = made(&result);
    assert_eq!(ids(&result, "deleted"), [1, 2, 3, 4, 5]);
    let d = doc(&s);
    assert_eq!(top(d), [new]);
    assert_near("the rectangle less the hole", area(d, new), 15.0);
    assert_eq!(section_count(d, new), 2);
}

#[test]
fn a_connector_after_the_first_shape_goes_and_takes_nothing_away() {
    let mut s = blank_session();
    let (a, far) = (instance(&mut s, (2.0, 2.0, 4.0, 4.0)), instance(&mut s, (7.0, 1.0, 8.0, 2.0)));
    let connector = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": far}})));
    assert_eq!(check_shape_ops(doc(&s), 1, Op::Subtract, &[a, connector]), Ok(()));
    let new = made(&run(&mut s, "shape.subtract", json!({"ids": [a, connector]})));
    let d = doc(&s);
    assert_near("area", area(d, new), 4.0);
    assert!(d.find_shape(Owner::Page(1), connector).is_none(), "the connector goes");
    assert!(d.find_shape(Owner::Page(1), far).is_some(), "what it was glued to stays");
    assert!(d.page(1).unwrap().connects.iter().all(|c| c.from_sheet != connector));
    // First, it is refused as before: it has no fill area to cut from.
    let mut s = blank_session();
    let (a, far) = (instance(&mut s, (2.0, 2.0, 4.0, 4.0)), instance(&mut s, (7.0, 1.0, 8.0, 2.0)));
    let connector = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": far}})));
    let before = snapshot(&s);
    let error = error_of(&mut s, "shape.subtract", &json!({"ids": [connector, a]}));
    assert!(error.to_string().contains("is a connector"), "{error}");
    assert_unchanged(&s, &before, "a connector first");
}

#[test]
fn a_locked_line_refuses_the_command_and_so_do_a_line_first_and_an_intersect() {
    let a = rect(1, (2.0, 2.0, 4.0, 4.0)).build();
    let locked = line(2, ACROSS[0], ACROSS[1]).cell("LockDelete", value("1")).build();
    let mut s = session_with(vec![a, locked]);
    let before = snapshot(&s);
    let error = error_of(&mut s, "shape.subtract", &json!({"ids": [1, 2]}));
    assert!(error.to_string().contains("cannot be deleted"), "{error}");
    assert_unchanged(&s, &before, "a locked line");

    let mut s = rectangle_and_line();
    let before = snapshot(&s);
    let error = error_of(&mut s, "shape.subtract", &json!({"ids": [2, 1]}));
    assert!(error.to_string().contains("needs a fill area in the first shape"), "{error}");
    assert_unchanged(&s, &before, "a line first");
    let why = check_shape_ops(doc(&s), 1, Op::Subtract, &[2, 1]).unwrap_err();
    assert!(why.contains("fill area"), "{why}");
    let error = error_of(&mut s, "shape.intersect", &json!({"ids": [1, 2]}));
    assert!(error.to_string().contains("needs a fill area in each shape"), "{error}");
    assert_unchanged(&s, &before, "Intersect");
}
