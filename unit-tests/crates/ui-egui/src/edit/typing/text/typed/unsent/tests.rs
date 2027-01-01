//! The tests of the trial copy of the words of an open box: the boxes that keep no words in it.

use diacraft_engine::Session;
use serde_json::json;

use super::*;
use crate::edit::typing::text::plain_text;

/// A window with a rectangle and its box open, holding `words` that the drawing has not. → the page and the shape.
fn with_words_typed(words: &str) -> (DiacraftApp, u32, u32) {
    let mut app = DiacraftApp::new(Session::isolated(), None);
    app.execute("file.new", &json!({})).unwrap();
    let page = app.session.document().unwrap().pages.get(0).unwrap().id;
    let answer = app.execute("shape.drop", &json!({"page": page, "master": "rectangle", "x": 2, "y": 2})).unwrap();
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    app.start_text(page, id);
    app.type_in_the_open_box(words);
    (app, page, id)
}

/// A box whose text was locked behind it, as a program that writes the cell while the box is open leaves it, is copied without the words: the command that leaving the box would send is
/// refused.
#[test]
fn a_locked_text_leaves_the_copy_without_the_words() {
    let (mut app, page, id) = with_words_typed("typed");
    // Without the window, so that the box stays open.
    app.session.execute("shape.protect", &json!({"ids": [id], "page": page, "locks": {"text_edit": true}})).unwrap();
    assert!(app.unsent_words().is_some());
    let trial = app.session_with_unsent_words().expect("a copy is made");
    assert_eq!(plain_text(trial.document().unwrap(), page, id), "");
    assert_eq!(app.ui.edit.text.as_ref().unwrap().text, "typed", "the box keeps its words");
}

/// A box that holds nothing the drawing lacks, and one that only shows the words for reading, have no words to send.
#[test]
fn a_box_with_nothing_to_send_has_no_words() {
    let (mut app, _page, _id) = with_words_typed("");
    assert!(app.unsent_words().is_none() && app.session_with_unsent_words().is_none());
    let (mut shown, _page, _id) = with_words_typed("typed");
    assert!(shown.unsent_words().is_some());
    shown.ui.edit.text.as_mut().unwrap().review = true;
    assert!(shown.unsent_words().is_none());
    app.ui.edit.text = None;
    assert!(app.unsent_words().is_none());
}

/// The words of a box change their state with each change of them, and stay while nothing is typed.
#[test]
fn the_words_of_a_box_are_a_new_state_after_each_change() {
    let (mut app, _page, _id) = with_words_typed("typed");
    let first = app.unsent_words().unwrap();
    assert!(first.ptr_eq(&app.unsent_words().unwrap()), "nothing typed, the same state");
    app.type_in_the_open_box("typed more");
    assert!(!first.ptr_eq(&app.unsent_words().unwrap()));
}
