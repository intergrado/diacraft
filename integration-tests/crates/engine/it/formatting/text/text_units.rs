//! The units that the lengths of a text show in (`docs/commands/shapes.md`): the `U` of each cell, which `text.format` gives it with `unit` and which a call that names none
//! leaves.

use diacraft_engine::Session;
use diacraft_engine::formatting::{TextLength, text_settings};
use diacraft_units::Unit;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::{blank_session, check_session, run};

fn labelled() -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Hello world" }));
    (s, id)
}

/// The unit that `length` of the shape says, at the character `at` of its text.
fn unit_at(s: &Session, id: u32, length: TextLength, at: usize) -> Option<Unit> {
    text_settings(doc(s), 1, &[id], Some(at)).unwrap()[0].units.get(&length).copied()
}

/// What `text.settings` answers for the shape: the number each length takes a value by.
fn amount(s: &mut Session, id: u32, length: TextLength) -> f64 {
    run(s, "text.settings", json!({ "ids": [id] }))["shapes"][0][length.key()].as_f64().unwrap()
}

fn format(s: &mut Session, id: u32, mut keys: Value) -> Value {
    keys["ids"] = json!([id]);
    run(s, "text.format", keys)
}

fn steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

/// Each length takes a unit with its number. The number alone, given next, leaves the unit, and the unit alone is a change.
#[test]
fn each_length_of_a_text_keeps_the_unit_it_was_given() {
    for length in TextLength::ALL {
        let (mut s, id) = labelled();
        let key = length.key();
        format(&mut s, id, json!({ key: 3.0, "unit": { key: "MM" } }));
        assert_eq!((unit_at(&s, id, length, 0), amount(&mut s, id, length)), (Some(Unit::Millimetre), 3.0), "{key}");
        format(&mut s, id, json!({ key: 5.0 }));
        assert_eq!((unit_at(&s, id, length, 0), amount(&mut s, id, length)), (Some(Unit::Millimetre), 5.0), "{key}: a number with no unit");
        let before = steps(&s);
        format(&mut s, id, json!({ key: 5.0, "unit": { key: "CM" } }));
        assert_eq!((unit_at(&s, id, length, 0), steps(&s)), (Some(Unit::Centimetre), before + 1), "{key}: the unit alone");
        format(&mut s, id, json!({ key: 5.0, "unit": { key: "CM" } }));
        assert_eq!(steps(&s), before + 1, "{key}: the unit it has");
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// An inch is written so that it is told from the `IN` of a length nobody chose a unit for: the box of a margin is in points then, and that of an indent in the unit of the paper.
#[test]
fn an_inch_that_was_asked_for_is_told_from_no_unit() {
    let (mut s, id) = labelled();
    assert_ne!(unit_at(&s, id, TextLength::MarginLeft, 0), Some(Unit::InchFine));
    format(&mut s, id, json!({"margin_left": 7.2, "ind_left": 0.5, "unit": {"margin_left": "IN", "ind_left": "IN"}}));
    assert_eq!(
        (unit_at(&s, id, TextLength::MarginLeft, 0), unit_at(&s, id, TextLength::IndLeft, 0)),
        (Some(Unit::InchFine), None),
        "a page in inches"
    );
    run(&mut s, "page.units", json!({"units": "MM", "page": 1}));
    format(&mut s, id, json!({"ind_left": 0.5, "unit": {"ind_left": "IN"}}));
    assert_eq!(unit_at(&s, id, TextLength::IndLeft, 0), Some(Unit::InchFine), "a page in millimetres");
}

/// The unit goes where the number goes: to the characters of a range alone.
#[test]
fn a_range_takes_the_unit_and_the_rest_of_the_text_does_not() {
    let (mut s, id) = labelled();
    format(&mut s, id, json!({"spacing": 2.0, "start": 0, "end": 5, "unit": {"spacing": "MM"}}));
    assert_eq!(unit_at(&s, id, TextLength::Spacing, 2), Some(Unit::Millimetre));
    assert_ne!(unit_at(&s, id, TextLength::Spacing, 8), Some(Unit::Millimetre));
}

#[test]
fn what_is_no_unit_of_a_length_of_the_text_is_refused_and_changes_nothing() {
    let (mut s, id) = labelled();
    let before = doc(&s).clone();
    for unit in [
        json!("MM"),
        json!({"margin_left": "DEG"}),
        json!({"margin_left": 3}),
        json!({"size": "MM"}),
        json!({"weight": "MM"}),
        json!({"ind_left": "MM"}),
    ] {
        let refused = s.execute("text.format", &json!({"ids": [id], "margin_left": 3.0, "unit": unit})).unwrap_err().to_string();
        assert!(refused.contains("unit"), "{unit}: {refused}");
    }
    assert!(*doc(&s) == before);
}

/// The step of a length given with a unit has the name it has without one.
#[test]
fn a_unit_does_not_rename_the_step() {
    let (mut s, id) = labelled();
    let last = |s: &Session| s.history().unwrap().next_undo_label().unwrap().to_owned();
    run(&mut s, "shape.format", json!({"ids": [id], "weight": 2.0}));
    let named = last(&s);
    run(&mut s, "shape.format", json!({"ids": [id], "weight": 3.0, "unit": {"weight": "MM"}}));
    assert_eq!(last(&s), named);
    format(&mut s, id, json!({"margin_left": 2.0}));
    let named = last(&s);
    format(&mut s, id, json!({"margin_left": 3.0, "unit": {"margin_left": "MM"}}));
    assert_eq!(last(&s), named);
}

/// The formatting of the next shapes takes the unit of a weight and of a rounding as that of a shape does, and a shape drawn then has them.
#[test]
fn the_next_shapes_take_the_units_that_were_given() {
    let mut s = blank_session();
    run(&mut s, "document.next_format", json!({"weight": 5.0, "rounding": 0.25, "unit": {"weight": "MM", "rounding": "CM"}}));
    let drawn = run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.0]]}))["id"].as_u64().unwrap() as u32;
    let shape = doc(&s).page(1).unwrap().shapes.iter().find(|shape| shape.id == drawn).unwrap();
    let unit = |name: &str| shape.sheet.cell(name).and_then(|cell| cell.unit.as_deref());
    assert_eq!((unit("LineWeight"), unit("Rounding")), (Some("MM"), Some("CM")));
}
