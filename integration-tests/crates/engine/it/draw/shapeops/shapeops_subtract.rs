//! Subtract makes a new shape, as Union does: a new number, the words and the look of the first shape and no Shape Data (B17).
//! Numbers are inches on a page of the default scale.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Owner, RowKey, SectionKey, Value};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapeops::shapeops::{area, assert_near, at, doc, ids, made, num, top};
use crate::draw::shapeops::shapeops_cases::{edit_shape, id_of, instance, text_of};
use crate::{blank_session, run, snapshot};

fn value(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

/// A (0, 0)-(4, 4) red with the words "A" and B (1, 1)-(2, 2) with the words "B", each an instance of a master with a Shape Data row.
fn two() -> (Session, u32, u32) {
    let mut s = blank_session();
    let (a, b) = (instance(&mut s, (0.0, 0.0, 4.0, 4.0)), instance(&mut s, (1.0, 1.0, 2.0, 2.0)));
    run(&mut s, "shape.format", json!({"ids": [a], "fill": "#FF0000"}));
    for (id, words) in [(a, "A"), (b, "B")] {
        run(&mut s, "shape.set_text", json!({"id": id, "text": words}));
        edit_shape(&mut s, id, |shape| {
            let sheet = Arc::make_mut(&mut shape.sheet);
            sheet.set_cell(&CellAddr::in_row("Property", None, RowKey::name("Cost"), "Value"), value("5")).unwrap();
        });
    }
    (s, a, b)
}

#[test]
fn subtract_makes_a_new_shape_with_the_words_and_look_of_the_first_and_no_shape_data() {
    let (mut s, a, b) = two();
    let fill = run(&mut s, "shape.formatting", json!({"ids": [a]}))["shapes"][0]["fill"].clone();
    let before = snapshot(&s);
    let result = run(&mut s, "shape.subtract", json!({"ids": [a, b]}));
    let new = made(&result);
    assert!(new != a && new != b, "a new number: {new}");
    assert_eq!(ids(&result, "deleted"), [a, b]);
    assert_eq!(run(&mut s, "shape.formatting", json!({"ids": [new]}))["shapes"][0]["fill"], fill, "the first shape's look");
    let d = doc(&s);
    assert_eq!(top(d), [new]);
    assert_eq!(text_of(d, new).as_deref(), Some("A"), "the first shape's words");
    let shape = d.shape(&at(d, new)).unwrap();
    assert!(shape.sheet.section(&SectionKey::new("Property", None)).is_none(), "no Shape Data");
    assert!(shape.master.is_none(), "no master");
    assert_near("area", area(d, new), 15.0);
    for (cell, want) in [("Width", 4.0), ("Height", 4.0), ("PinX", 2.0), ("PinY", 2.0), ("Angle", 0.0)] {
        assert_near(cell, num(d, new, cell), want);
    }
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), before.document.as_ref().unwrap(), "one step");
}

#[test]
fn a_connector_glued_to_the_first_shape_keeps_its_end_unglued_as_with_union() {
    let (mut s, a, b) = two();
    let far = instance(&mut s, (8.0, 1.0, 9.0, 2.0));
    let connector = id_of(&run(&mut s, "connector.add", json!({"from": {"id": far}, "to": {"id": a, "point": 0}})));
    let end = (num(doc(&s), connector, "EndX"), num(doc(&s), connector, "EndY"));
    let new = made(&run(&mut s, "shape.subtract", json!({"ids": [a, b]})));
    let d = doc(&s);
    assert!(d.find_shape(Owner::Page(1), connector).is_some(), "the connector stays");
    assert!(d.page(1).unwrap().connects.iter().all(|c| c.to_sheet != a && c.to_sheet != new), "its end is glued to nothing");
    assert_near("EndX", num(d, connector, "EndX"), end.0);
    assert_near("EndY", num(d, connector, "EndY"), end.1);
}
