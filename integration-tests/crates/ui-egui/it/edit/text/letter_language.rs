//! Japanese and Chinese typed or pasted into a shape get their language when the text ends.

use diacraft_doc::{CellAddr, Lookup, Owner, RowKey};
use egui::{Event, Key};
use serde_json::json;

use crate::edit::text::autocorrect::turn_off;
use crate::edit::text::editing::{drag_tile_to, edit_window, key, shape_ids, type_text};
use crate::files::saving::ctrl;
use crate::support::{Window, run_command};

/// A window with one rectangle whose text is open and AutoCorrect off.
fn open_box() -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    turn_off(&mut w);
    run_command(&mut w, "window.editText", json!({"id": id}));
    (w, id)
}

/// The `LangID` that shape `id` of the first page holds itself on `Character` row 0.
fn own_language(w: &Window, id: u32) -> Option<String> {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), id).unwrap();
    match doc.shape(&at).unwrap().sheet.lookup(&CellAddr::in_row("Character", None, RowKey::Ix(0), "LangID")) {
        Lookup::Found(cell) => cell.value.as_ref().map(|value| value.text().to_owned()),
        _ => None,
    }
}

#[test]
fn text_typed_in_two_goes_gets_its_language_once_at_the_end_in_one_undo_step() {
    let (mut w, id) = open_box();
    type_text(&mut w, "水温");
    assert_eq!(own_language(&w, id), None, "nothing is settled while the text is open");
    type_text(&mut w, "を測る");
    key(&mut w, Key::Enter, ctrl());
    assert_eq!(own_language(&w, id).as_deref(), Some("ja-JP"));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(own_language(&w, id), None);
}

#[test]
fn a_paste_gets_its_language_when_the_text_ends() {
    let (mut w, id) = open_box();
    w.input_mut().events.push(Event::Paste("检查阀门".to_owned()));
    w.step();
    key(&mut w, Key::Enter, ctrl());
    assert_eq!(own_language(&w, id).as_deref(), Some("zh-CN"));
}
