//! One shape selected: Union, Combine, Intersect, Subtract and Join run, and leave one new plain shape in the old one's place, with its words and
//! its formatting and no master and no Shape Data. Numbers are inches on a page of the default
//! scale.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, SectionKey, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::{Op, check_shape_ops};
use serde_json::{Value as Json, json};

use crate::draw::shapeops::shapeops::{area, assert_near, assert_unchanged, at, doc, error_of, ids, line, made, num, rect, session_with, top};
use crate::draw::shapeops::shapeops_cases::{edit_shape, instance, text_of};
use crate::draw::shapeops::shapeops_trim::ellipse;
use crate::{blank_session, run, snapshot};

/// The five that needed two shapes, with the name of the step each makes.
const FIVE: [(Op, &str); 5] =
    [(Op::Union, "Union"), (Op::Combine, "Combine"), (Op::Intersect, "Intersect"), (Op::Subtract, "Subtract"), (Op::Join, "Join")];

fn value(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

/// An instance of the Rectangle master, (1, 1)-(3, 3), red, with the words "A" and a Shape Data row `Cost` of 5.
fn worded_instance() -> (Session, u32) {
    let mut s = blank_session();
    let id = instance(&mut s, (1.0, 1.0, 3.0, 3.0));
    run(&mut s, "shape.format", json!({"ids": [id], "fill": "#FF0000"}));
    run(&mut s, "shape.set_text", json!({"id": id, "text": "A"}));
    edit_shape(&mut s, id, |shape| {
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.set_cell(&CellAddr::in_row("Property", None, RowKey::name("Cost"), "Value"), value("5")).unwrap();
    });
    (s, id)
}

fn fill_of(s: &mut Session, id: u32) -> Json {
    run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0]["fill"].clone()
}

#[test]
fn each_of_the_five_takes_one_shape_and_leaves_a_plain_shape_in_its_place_with_its_words_and_fill() {
    for (op, step) in FIVE {
        let (mut s, a) = worded_instance();
        let fill = fill_of(&mut s, a);
        let before = snapshot(&s);
        let result = run(&mut s, op.id(), json!({"ids": [a]}));
        let new = made(&result);
        assert_ne!(new, a, "{step}: a new shape");
        assert_eq!(ids(&result, "deleted"), [a], "{step}: the old one goes");
        assert_eq!(result["kept"], Json::Null, "{step}");
        assert_eq!(fill_of(&mut s, new), fill, "{step}: the same fill");
        let d = doc(&s);
        assert_eq!(top(d), [new], "{step}");
        for (cell, want) in [("PinX", 2.0), ("PinY", 2.0), ("Width", 2.0), ("Height", 2.0)] {
            assert_near(&format!("{step}: {cell}"), num(d, new, cell), want);
        }
        assert_near(&format!("{step}: area"), area(d, new), 4.0);
        assert_eq!(text_of(d, new).as_deref(), Some("A"), "{step}: the words stay");
        let shape = d.shape(&at(d, new)).unwrap();
        assert!(shape.master.is_none() && !shape.is_instance(), "{step}: no master");
        assert!(shape.sheet.section(&SectionKey::new("Property", None)).is_none(), "{step}: no Shape Data");
        assert_eq!(snapshot(&s).next_undo.as_deref(), Some(step), "{step}");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(doc(&s), before.document.as_ref().unwrap(), "{step}: one Undo gives the old shape back");
    }
}

#[test]
fn check_says_each_of_the_five_can_run_with_one_shape_and_still_needs_one() {
    let s = session_with(vec![rect(1, (0.0, 0.0, 2.0, 2.0)).build()]);
    let d = doc(&s);
    for (op, step) in FIVE {
        assert_eq!(check_shape_ops(d, 1, op, &[1]), Ok(()), "{step}");
        assert_eq!(check_shape_ops(d, 1, op, &[1, 1]), Ok(()), "{step}: a shape named twice is one");
        let why = check_shape_ops(d, 1, op, &[]).unwrap_err();
        assert!(why.contains(&format!("{step} needs a shape")), "{why}");
    }
}

#[test]
fn an_ellipse_alone_keeps_its_box_and_area_through_union() {
    let mut s = session_with(vec![ellipse(1, (1.0, 1.0, 3.0, 2.0)).build()]);
    let new = made(&run(&mut s, "shape.union", json!({"ids": [1]})));
    let d = doc(&s);
    for (cell, want) in [("Width", 2.0), ("Height", 1.0), ("PinX", 2.0), ("PinY", 1.5)] {
        assert!((num(d, new, cell) - want).abs() < 1.0e-4, "{cell}: {}", num(d, new, cell));
    }
    assert!((area(d, new) - std::f64::consts::FRAC_PI_2).abs() < 1.0e-3, "{}", area(d, new));
}

#[test]
fn an_open_line_alone_is_taken_by_combine_and_join_and_refused_where_an_area_is_needed() {
    for command in ["shape.combine", "shape.join"] {
        let mut s = session_with(vec![line(1, (0.0, 0.0), (2.0, 1.0)).build()]);
        let new = made(&run(&mut s, command, json!({"ids": [1]})));
        let d = doc(&s);
        for (cell, want) in [("Width", 2.0), ("Height", 1.0), ("PinX", 1.0), ("PinY", 0.5)] {
            assert_near(&format!("{command}: {cell}"), num(d, new, cell), want);
        }
    }
    let mut s = session_with(vec![line(1, (0.0, 0.0), (2.0, 1.0)).build()]);
    let before = snapshot(&s);
    for command in ["shape.union", "shape.intersect", "shape.subtract"] {
        let error = error_of(&mut s, command, &json!({"ids": [1]}));
        assert!(error.to_string().contains("needs a fill area"), "{command}: {error}");
        assert_unchanged(&s, &before, command);
    }
}

#[test]
fn a_lock_still_refuses_one_shape() {
    let locked = |name: &str| session_with(vec![rect(1, (0.0, 0.0, 2.0, 2.0)).cell(name, value("1")).build()]);
    for (op, step) in FIVE {
        let mut s = locked("LockDelete");
        let before = snapshot(&s);
        let error = error_of(&mut s, op.id(), &json!({"ids": [1]}));
        assert!(error.to_string().contains("cannot be deleted"), "{step}: {error}");
        assert_unchanged(&s, &before, step);
    }
    // Subtract keeps no vertex of the shape, so `LockVtxEdit` does not refuse it.
    let mut s = locked("LockVtxEdit");
    run(&mut s, "shape.subtract", json!({"ids": [1]}));
}
