//! Union takes a line, an open path or a connector beside a shape with a fill area: it adds nothing and goes.
//! Numbers are inches on a page of the default scale.

use diacraft_doc::{Cell, Owner, Value};
use diacraft_engine::draw::{Op, check_shape_ops};
use serde_json::{Value as Json, json};

use crate::draw::shapeops::shapeops::{area, assert_near, assert_unchanged, doc, error_of, line, local, made, num, rect, session_with, top};
use crate::draw::shapeops::shapeops_cases::{cells_of, id_of, instance, text_of};
use crate::{blank_session, run, snapshot};

fn value(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

fn box_of_two_to_four(d: &diacraft_doc::Document, id: u32) {
    for (cell, want) in [("PinX", 3.0), ("PinY", 3.0), ("Width", 2.0), ("Height", 2.0)] {
        assert_near(cell, num(d, id, cell), want);
    }
    assert_near("area", area(d, id), 4.0);
}

fn union(s: &mut diacraft_engine::Session, named: &[u32]) -> Json {
    run(s, "shape.union", json!({"ids": named}))
}

#[test]
fn a_line_across_a_rectangle_adds_nothing_and_goes_with_what_stood_out_of_it() {
    let a = rect(1, (2.0, 2.0, 4.0, 4.0)).cell("FillForegnd", value("#FF0000")).text("A").build();
    let mut s = session_with(vec![a, line(2, (1.0, 3.0), (5.0, 3.0)).text("L").build()]);
    assert_eq!(check_shape_ops(doc(&s), 1, Op::Union, &[1, 2]), Ok(()));
    let new = made(&union(&mut s, &[1, 2]));
    let d = doc(&s);
    box_of_two_to_four(d, new);
    assert_eq!(local(d, new, "FillForegnd").and_then(|(_, v)| v).as_deref(), Some("#FF0000"));
    assert_eq!(text_of(d, new).as_deref(), Some("A"), "the first shape's words");
    assert_eq!(top(d), [new], "the line is gone");
}

#[test]
fn a_connector_beside_a_rectangle_goes_and_what_it_was_glued_to_stays() {
    let mut s = blank_session();
    let (a, d_) = (instance(&mut s, (2.0, 2.0, 4.0, 4.0)), instance(&mut s, (7.0, 1.0, 8.0, 2.0)));
    let connector = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": d_}})));
    let other = cells_of(doc(&s), d_);
    let new = made(&union(&mut s, &[a, connector]));
    let d = doc(&s);
    box_of_two_to_four(d, new);
    assert!(d.find_shape(Owner::Page(1), connector).is_none(), "the connector goes");
    assert_eq!(cells_of(d, d_), other, "D is as it was");
    assert!(d.page(1).unwrap().connects.iter().all(|c| c.from_sheet != connector), "and no glue is left of it");
}

#[test]
fn a_line_selected_first_gives_the_look_and_the_words_of_the_line() {
    let a = rect(1, (2.0, 2.0, 4.0, 4.0)).build();
    let l = line(2, (1.0, 3.0), (5.0, 3.0)).cell("LineColor", value("#0000FF")).text("L").build();
    let mut s = session_with(vec![a, l]);
    let new = made(&union(&mut s, &[2, 1]));
    let d = doc(&s);
    box_of_two_to_four(d, new);
    assert_eq!(local(d, new, "LineColor").and_then(|(_, v)| v).as_deref(), Some("#0000FF"));
    assert_eq!(text_of(d, new).as_deref(), Some("L"));
}

#[test]
fn union_of_lines_alone_and_of_a_locked_line_is_refused() {
    let mut s = session_with(vec![line(1, (0.0, 0.0), (1.0, 1.0)).build(), line(2, (0.0, 1.0), (1.0, 0.0)).build()]);
    let before = snapshot(&s);
    let error = error_of(&mut s, "shape.union", &json!({"ids": [1, 2]}));
    assert!(error.to_string().contains("needs a fill area"), "{error}");
    assert_unchanged(&s, &before, "a Union of lines");
    let a = rect(1, (0.0, 0.0, 2.0, 2.0)).build();
    let locked = line(2, (1.0, -1.0), (1.0, 3.0)).cell("LockDelete", value("1")).build();
    let mut s = session_with(vec![a, locked]);
    let before = snapshot(&s);
    let error = error_of(&mut s, "shape.union", &json!({"ids": [1, 2]}));
    assert!(error.to_string().contains("cannot be deleted"), "{error}");
    assert_unchanged(&s, &before, "a locked line");
    // Intersect deletes every shape too, and the lock is read before what the shapes can fill.
    let why = check_shape_ops(doc(&s), 1, Op::Intersect, &[1, 2]).unwrap_err();
    assert!(why.contains("cannot be deleted"), "{why}");
    // With no lock the line is what Intersect refuses, which Union takes.
    let s = session_with(vec![rect(1, (0.0, 0.0, 2.0, 2.0)).build(), line(2, (1.0, -1.0), (1.0, 3.0)).build()]);
    let why = check_shape_ops(doc(&s), 1, Op::Intersect, &[1, 2]).unwrap_err();
    assert!(why.contains("fill area"), "{why}");
}
