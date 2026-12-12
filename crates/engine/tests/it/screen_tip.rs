//! Editing, inheritance and storage of a shape's hover tip.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::native_common::Dir;
use crate::{blank_session, run};

const WORDS: &str = "  “Inlet” & \"return\"\nCheck first.  ";

fn rectangle(s: &mut Session) -> u64 {
    run(s, "shape.drop", json!({"page": 1, "master": "rectangle", "x": 3, "y": 3}))["id"].as_u64().unwrap()
}

fn tip(s: &mut Session, id: u64) -> Value {
    run(s, "shape.screen_tip", json!({"id": id, "page": 1}))
}

fn set(s: &mut Session, id: u64, text: &str) -> Value {
    run(s, "shape.set_screen_tip", json!({"id": id, "page": 1, "text": text}))
}

#[test]
fn a_screen_tip_is_set_changed_cleared_and_undone() {
    let mut s = blank_session();
    let id = rectangle(&mut s);
    assert_eq!(tip(&mut s, id)["text"], "");
    let steps = s.history().unwrap().undo_len();
    assert_eq!(set(&mut s, id, WORDS)["changed"], true);
    assert_eq!(tip(&mut s, id)["text"], WORDS);
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(set(&mut s, id, WORDS)["changed"], false, "same text is no edit");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(set(&mut s, id, "changed")["changed"], true);
    assert_eq!(set(&mut s, id, "")["changed"], true);
    assert_eq!(tip(&mut s, id)["text"], "");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(tip(&mut s, id)["text"], "changed");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(tip(&mut s, id)["text"], WORDS);
}

#[test]
fn an_invalid_or_guarded_screen_tip_is_refused_without_an_edit() {
    let mut s = blank_session();
    let id = rectangle(&mut s);
    for (text, words) in [("bad\0text".to_owned(), "control"), ("a".repeat(4_097), "at most")] {
        let steps = s.history().unwrap().undo_len();
        let error = s.execute("shape.set_screen_tip", &json!({"page": 1, "id": id, "text": text})).unwrap_err();
        assert!(error.to_string().contains(words), "{error}");
        assert_eq!(s.history().unwrap().undo_len(), steps);
    }
    set(&mut s, id, "before");
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Comment", "formula": "=GUARD(\"read me\")"}));
    let steps = s.history().unwrap().undo_len();
    let error = s.execute("shape.set_screen_tip", &json!({"page": 1, "id": id, "text": "try again"})).unwrap_err();
    assert!(error.to_string().contains("GUARD"), "{error}");
    assert_eq!(s.history().unwrap().undo_len(), steps);
    assert_eq!(tip(&mut s, id)["text"], "read me");
}

#[test]
fn clearing_an_inherited_tip_keeps_an_empty_local_value_and_undo_restores_the_master() {
    use diacraft_doc::{Cell, CellAddr, CellEdit, Owner, ShapeRef, SheetRef, Value, WriteOrigin};

    let mut s = blank_session();
    let made = run(&mut s, "shape.drop", json!({"page": 1, "master": "rectangle", "x": 3, "y": 3}));
    let id = made["id"].as_u64().unwrap();
    let master = u32::try_from(made["master"].as_u64().unwrap()).unwrap();
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Master(master), 0));
    s.edit("Give the rectangle master a tip", |doc| {
        doc.write_cell(
            &sheet,
            &CellAddr::direct("Comment"),
            CellEdit::Cell(Cell::constant(Value::from_text("master tip")).with_unit("STR")),
            WriteOrigin::Automation,
        )
        .unwrap();
        Ok(())
    })
    .unwrap();

    assert_eq!(tip(&mut s, id)["text"], "master tip");
    assert_eq!(set(&mut s, id, "")["changed"], true);
    assert_eq!(tip(&mut s, id)["text"], "");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(tip(&mut s, id)["text"], "master tip");
}

#[test]
fn a_screen_tip_survives_model_and_splice_saves() {
    let dir = Dir::new();
    for extension in ["diacraft", "vsdx", "odg"] {
        let path = dir.path(&format!("screen-tip.{extension}"));
        let mut s = blank_session();
        let id = rectangle(&mut s);
        set(&mut s, id, WORDS);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut reopened = Session::isolated();
        run(&mut reopened, "file.open", json!({"path": path}));
        assert_eq!(tip(&mut reopened, id)["text"], WORDS, "{extension}: model save");
        set(&mut reopened, id, "another tip");
        run(&mut reopened, "file.save", json!({}));
        run(&mut reopened, "file.open", json!({"path": path}));
        assert_eq!(tip(&mut reopened, id)["text"], "another tip", "{extension}: save in place");
    }
}

#[test]
fn a_screen_tip_is_not_painted_into_an_export() {
    let dir = Dir::new();
    let mut s = blank_session();
    let id = rectangle(&mut s);
    let tip_text = "THIS SCREEN TIP MUST NOT PRINT";
    set(&mut s, id, tip_text);
    let path = dir.path("drawing.svg");
    run(&mut s, "file.export", json!({"path": path, "page": 1}));
    let svg = std::fs::read_to_string(path).unwrap();
    assert!(!svg.contains(tip_text));
}
