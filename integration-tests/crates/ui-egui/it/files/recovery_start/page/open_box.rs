//! A copy of a page's store is written with the words of a box that is open, and no minute is waited for the box to end.

use super::*;

/// The words of the first shape on the first page of the copy `id`.
fn copy_words(storage: &Storage, id: &str) -> String {
    let session = copy_drawing(storage, id);
    let doc = session.document().unwrap();
    let sheet = doc.pages.get(0).unwrap();
    plain_text(doc, sheet.id, sheet.shapes.iter().next().unwrap().id)
}

fn only_copy(storage: &Storage) -> String {
    let ids: Vec<String> = storage.copies().keys().cloned().collect();
    assert_eq!(ids.len(), 1, "one copy");
    copy_words(storage, &ids[0])
}

#[test]
fn a_copy_that_is_due_is_written_with_the_words_of_the_open_box() {
    let storage = Storage::new();
    let (mut w, _page) = visit(&storage);
    let id = type_in_a_box(&mut w, 2.0, "One");
    let cursor = w.state().edited_text_selection();
    pass_the_interval(&mut w);
    assert_eq!(storage.writes(), 1, "at its time, and not a minute later");
    assert_eq!(only_copy(&storage), "One");
    assert_eq!(w.state().edited_text(), Some("One"), "the box is still open");
    assert_eq!(w.state().edited_text_selection(), cursor, "with the same cursor");
    let doc = w.state().session().document().unwrap();
    assert_eq!(plain_text(doc, doc.pages.get(0).unwrap().id, id), "", "the drawing is as it was");
    pass_the_interval(&mut w);
    pass_the_interval(&mut w);
    assert_eq!(storage.writes(), 1, "no second copy while nothing is typed");
}

/// A drawing that is saved and handed over has no copy, but the words of a box opened after that have one.
#[test]
fn the_words_of_a_box_on_a_saved_drawing_have_a_copy() {
    let _memory = Memory::on();
    let storage = Storage::new();
    let files = Files::new();
    let (mut w, _page) = visit_with_files(&storage, &files);
    change(&mut w, 2.0);
    let id = last_shape(&w);
    save(&mut w);
    pass_the_interval(&mut w);
    assert_eq!(storage.len(), 0, "a drawing that the browser has needs none");
    click_at(&mut w, 2.0, 2.0);
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "Two");
    pass_the_interval(&mut w);
    assert_eq!(only_copy(&storage), "Two");
    assert!(!w.state().session().is_dirty(), "the drawing is clean");
    assert_eq!(w.state().session().document().map(|doc| plain_text(doc, doc.pages.get(0).unwrap().id, id)), Some(String::new()));
    key(&mut w, Key::A, ctrl());
    key(&mut w, Key::Delete, Modifiers::NONE);
    pass_the_interval(&mut w);
    assert_eq!(storage.len(), 0, "with the words gone the copy has nothing to keep");
}
