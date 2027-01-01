//! The tests of the trial copy of a session: what a command does to it, and nothing to the session.

use std::sync::Arc;

use serde_json::json;

use super::*;

fn text_of(session: &Session, shape: u32) -> String {
    let doc = session.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let at = doc.find_shape(diacraft_doc::Owner::Page(page), shape).unwrap();
    doc.shape(&at).unwrap().text.as_ref().map(|text| format!("{:?}", text.parts)).unwrap_or_default()
}

fn with_a_box() -> (Session, u32, u32) {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let answer = s.execute("shape.drop", &json!({"page": page, "master": "rectangle", "x": 2, "y": 2})).unwrap();
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    (s, page, id)
}

/// A command on the trial changes the trial alone: the session keeps its document, its revision, its undo steps and its mark of changes.
#[test]
fn a_command_on_a_trial_changes_nothing_of_the_session() {
    let (s, page, id) = with_a_box();
    let doc = Arc::clone(&s.document_of(&DocId::Drawing).unwrap());
    let (revision, steps) = (s.revision(), s.history().unwrap().undo_len());
    let mut trial = s.recovery_trial().unwrap();
    trial.execute("shape.set_text", &json!({"page": page, "id": id, "text": "typed"})).unwrap();
    assert!(text_of(&trial, id).contains("typed"));
    assert!(!text_of(&s, id).contains("typed"));
    assert!(Arc::ptr_eq(&s.document_of(&DocId::Drawing).unwrap(), &doc));
    assert_eq!((s.revision(), s.history().unwrap().undo_len()), (revision, steps));
    assert!(trial.recovery_capture().is_some(), "the trial has changes to keep");
}

/// The master window that is active stays so on the trial, and what a command does there is in the drawing's copy, in the master the window's changes go into.
#[test]
fn a_trial_keeps_the_active_master_window() {
    let (mut s, _page, _id) = with_a_box();
    s.execute("master.edit", &json!({"master": "Rectangle"})).unwrap();
    assert_eq!(s.recovery_stencil_of_active(), None, "a master window of the drawing");
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let shape = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
    let mut trial = s.recovery_trial().unwrap();
    trial.execute("shape.set_text", &json!({"page": page, "id": shape, "text": "in the master"})).unwrap();
    assert!(!text_of(&s, shape).contains("in the master"));
    let mut capture = trial.recovery_capture().unwrap();
    assert_eq!(capture.take_in_windows(), ["Rectangle (recovered)"]);
}
