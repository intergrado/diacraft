//! A character typed, and F2, with several shapes selected (a letter "starts typing into the selection"): the words of the first
//! shape selected open, the others leave the selection as a double click has it, and a first shape that may not be edited says why in the status bar. The
//! keys are given to the window as a person's would be, and what is checked is the box that opens, the selection and the words in the drawing.

use diacraft_doc::{CellAddr, CellEdit, Owner, SheetRef, Value, WriteOrigin};
use diacraft_engine::draw::shown_text_view;
use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::text::editing::{edit_window, edit_window_on, key, legacy_drop, type_text};
use crate::support::{Window, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];

/// The characters shape `id` of the first page shows.
fn text_of(w: &Window, id: u32) -> String {
    let doc = w.state().session().document().unwrap();
    shown_text_view(doc, doc.pages.get(0).unwrap().id, id).unwrap().chars
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

/// Two rectangles, both selected in the order given: the window and the shapes, the one selected first first.
fn two_selected(backwards: bool) -> (Window, u32, u32) {
    let mut w = edit_window(SIZE);
    let a = legacy_drop(&mut w, "rectangle", 3.0, 5.0);
    let b = legacy_drop(&mut w, "rectangle", 7.0, 5.0);
    let (first, second) = if backwards { (b, a) } else { (a, b) };
    run_command(&mut w, "edit.select", json!({"ids": [first, second]}));
    assert_eq!(w.state().selection(), [first, second], "both are selected, in the order given");
    (w, first, second)
}

/// The letter opens the box on the first shape selected and is in its words once; the other shape is not selected any more and holds nothing. The order of the
/// selection, and not of the shapes, says which is first.
#[test]
fn a_letter_with_two_shapes_selected_types_into_the_first() {
    for backwards in [false, true] {
        let (mut w, first, second) = two_selected(backwards);
        let steps = undo_steps(&w);
        type_text(&mut w, "x");
        assert_eq!(w.state().edited_text_shape(), Some(first), "the box is on the first selected");
        assert_eq!(w.state().edited_text(), Some("x"), "and holds the letter once");
        assert_eq!(w.state().selection(), [first], "the others leave the selection");
        key(&mut w, Key::Escape, Modifiers::NONE);
        assert_eq!((text_of(&w, first), text_of(&w, second)), ("x".to_owned(), String::new()));
        assert_eq!(undo_steps(&w), steps + 1, "one step");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// F2 does the same, with all the characters selected, as for one shape.
#[test]
fn f2_with_two_shapes_selected_opens_the_first() {
    for backwards in [false, true] {
        let (mut w, first, second) = two_selected(backwards);
        run_command(&mut w, "shape.set_text", json!({"id": first, "text": "one"}));
        run_command(&mut w, "edit.select", json!({"ids": [first, second]}));
        key(&mut w, Key::F2, Modifiers::NONE);
        assert_eq!(w.state().edited_text_shape(), Some(first));
        assert_eq!((w.state().edited_text(), w.state().edited_text_selection()), (Some("one"), Some((0, 3))));
        assert_eq!(w.state().selection(), [first]);
    }
}

/// A first shape whose text is locked opens nothing and says why; it does not go on to the second, and the selection stays as it is.
#[test]
fn a_first_shape_that_may_not_be_edited_opens_nothing_and_says_why() {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let drop = |session: &mut diacraft_engine::Session, x: f64| {
        let dropped = session.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": x, "y": 5.0})).unwrap();
        u32::try_from(dropped["id"].as_u64().unwrap()).unwrap()
    };
    let (locked, free) = (drop(&mut session, 3.0), drop(&mut session, 7.0));
    session
        .edit("test: lock the text", |d| {
            let at = d.find_shape(Owner::Page(page), locked).unwrap();
            d.write_cell(&SheetRef::Shape(at), &CellAddr::direct("LockTextEdit"), CellEdit::Value(Value::from_text("1")), WriteOrigin::Automation)
                .map(|_| ())
                .map_err(|e| diacraft_engine::EngineError::Failed { cmd: "test".into(), msg: e.to_string() })
        })
        .unwrap();
    let mut w = edit_window_on(session, SIZE);
    for open_with_f2 in [false, true] {
        run_command(&mut w, "edit.select", json!({"ids": [locked, free]}));
        if open_with_f2 {
            key(&mut w, Key::F2, Modifiers::NONE);
        } else {
            type_text(&mut w, "x");
        }
        assert_eq!(w.state().edited_text_shape(), None, "F2 {open_with_f2}: no box opens, on the first or the second");
        assert_eq!(w.state().selection(), [locked, free], "F2 {open_with_f2}: the selection stays");
        let said = w.state().notice().unwrap_or_default().to_owned();
        assert!(said.contains("locked"), "F2 {open_with_f2}: the status bar says why: {said:?}");
        assert_eq!((text_of(&w, locked), text_of(&w, free)), (String::new(), String::new()));
    }
}
