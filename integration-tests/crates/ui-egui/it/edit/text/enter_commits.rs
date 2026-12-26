//! The check box "Pressing ENTER commits shape text" of File, Options, Advanced: off, Enter starts a new line of the text being
//! typed on the page and Ctrl+Enter ends it; on, Enter ends it too and Shift+Enter starts a new line. The keys and an input method's events are given to egui as a person's would be.

use diacraft_ui_egui::edit::plain_text;
use egui::{Event, ImeEvent, Key, Modifiers};
use serde_json::json;

use crate::edit::text::autocorrect::turn_off;
use crate::edit::text::editing::{click_at, drag_tile_to, edit_window, key, shape_ids, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, press, run_command};

/// The text of shape `id` of the first page, as the drawing has it.
fn text_of(w: &Window, id: u32) -> String {
    let doc = w.state().session().document().unwrap();
    plain_text(doc, doc.pages.get(0).unwrap().id, id)
}

/// Sets the box, as OK does.
fn set_enter(w: &mut Window, on: bool) {
    run_command(w, "window.enterEndsText", json!({"on": on}));
}

/// A window with one rectangle whose text is open, the box `on` and AutoCorrect off.
fn open_box(on: bool) -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    set_enter(&mut w, on);
    turn_off(&mut w);
    run_command(&mut w, "window.editText", json!({"id": id}));
    assert_eq!(w.state().edited_text_shape(), Some(id), "the text is open");
    (w, id)
}

fn is_open(w: &Window) -> bool {
    w.state().edited_text().is_some()
}

/// One event of an input method, and the frame that takes it.
fn give(w: &mut Window, event: ImeEvent) {
    w.input_mut().events.push(Event::Ime(event));
    w.step();
}

fn preedit(text: &str) -> ImeEvent {
    ImeEvent::Preedit { text: text.to_owned(), active_range_chars: None }
}

/// The texts of the drawing's comments.
fn comments(w: &Window) -> Vec<String> {
    w.state().session().document().unwrap().comments.iter().map(|c| c.text.to_string()).collect()
}

#[test]
fn the_box_is_off_at_first_and_enter_starts_a_new_line() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    assert_eq!(w.state().window_state()["enterEndsText"], json!(false));
    turn_off(&mut w);
    run_command(&mut w, "window.editText", json!({"id": id}));
    type_text(&mut w, "one");
    key(&mut w, Key::Enter, Modifiers::NONE);
    type_text(&mut w, "two");
    assert_eq!(w.state().edited_text(), Some("one\ntwo"), "the text is still open");
    key(&mut w, Key::Enter, ctrl());
    assert!(!is_open(&w), "Ctrl+Enter ends the text");
    assert_eq!(text_of(&w, id), "one\ntwo");
}

#[test]
fn the_command_without_a_value_turns_the_box_over() {
    let mut w = edit_window([1280.0, 900.0]);
    for want in [true, false] {
        run_command(&mut w, "window.enterEndsText", json!({}));
        assert_eq!(w.state().window_state()["enterEndsText"], json!(want));
    }
}

#[test]
fn with_the_box_on_enter_ends_the_text_and_the_shape_is_selected() {
    let (mut w, id) = open_box(true);
    type_text(&mut w, "one");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(!is_open(&w), "the text has ended");
    assert_eq!(text_of(&w, id), "one");
    assert_eq!(w.state().selection(), &[id]);
}

#[test]
fn shift_enter_starts_a_new_line_and_ctrl_enter_ends_the_text_with_the_box_on_and_off() {
    for on in [false, true] {
        let (mut w, id) = open_box(on);
        type_text(&mut w, "one");
        key(&mut w, Key::Enter, Modifiers::SHIFT);
        type_text(&mut w, "two");
        assert_eq!(w.state().edited_text(), Some("one\ntwo"), "on: {on}");
        key(&mut w, Key::Enter, ctrl());
        assert!(!is_open(&w), "on: {on}");
        assert_eq!(text_of(&w, id), "one\ntwo", "on: {on}");
    }
}

#[test]
fn a_new_text_box_a_connectors_label_and_a_members_text_end_at_enter_too() {
    // A new text box of the Text tool.
    let mut w = edit_window([1280.0, 900.0]);
    set_enter(&mut w, true);
    run_command(&mut w, "tool.text", json!({}));
    click_at(&mut w, 4.0, 4.0);
    type_text(&mut w, "words");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(!is_open(&w), "a new box ends");
    assert_eq!(text_of(&w, shape_ids(&w)[0]), "words");

    // A connector's label, and the text of a shape in a group.
    let mut w = edit_window([1280.0, 900.0]);
    set_enter(&mut w, true);
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let mut run = |command: &str, params: serde_json::Value| {
        let answer = w.state_mut().execute(command, &params).unwrap();
        u32::try_from(answer["id"].as_u64().unwrap_or_default()).unwrap()
    };
    let member = run("shape.drop", json!({"master": "rectangle", "page": page, "x": 3.0, "y": 3.0}));
    let other = run("shape.drop", json!({"master": "rectangle", "page": page, "x": 6.0, "y": 3.0}));
    run("shape.group", json!({"ids": [member, other], "page": page}));
    let line = json!({"from": {"x": 2.0, "y": 7.0}, "to": {"x": 9.0, "y": 7.0}, "page": page});
    let connector = run("connector.add", line);
    w.rest();
    for id in [member, connector] {
        run_command(&mut w, "window.editText", json!({"id": id}));
        type_text(&mut w, "said");
        key(&mut w, Key::Enter, Modifiers::NONE);
        assert!(!is_open(&w), "shape {id}");
        assert_eq!(text_of(&w, id), "said", "shape {id}");
    }
}

#[test]
fn enter_does_not_end_the_text_while_an_input_method_composes() {
    let (mut w, _) = open_box(true);
    give(&mut w, preedit("にほ"));
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(is_open(&w), "a word is being composed");
    give(&mut w, preedit(""));
    give(&mut w, ImeEvent::Commit("日本".to_owned()));
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(!is_open(&w), "nothing is composed: Enter ends the text");
}

#[test]
fn the_enter_that_commits_a_word_in_the_same_frame_does_not_end_the_text() {
    let (mut w, _) = open_box(true);
    give(&mut w, preedit("にほ"));
    w.input_mut().events.push(Event::Ime(ImeEvent::Commit("日本".to_owned())));
    w.input_mut().events.push(Event::Key { key: Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE });
    w.step();
    w.rest();
    assert!(is_open(&w), "the Enter was the input method's");
}

#[test]
fn enter_in_a_ribbon_box_does_not_end_the_text() {
    let (mut w, id) = open_box(true);
    type_text(&mut w, "one");
    press(&mut w, "ribbon.Home.FontSize");
    w.rest();
    type_text(&mut w, "24");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(w.state().edited_text_shape(), Some(id), "the text is still open");
    assert!(w.state().edited_text().is_some_and(|text| text.starts_with("one")), "{:?}", w.state().edited_text());
}

#[test]
fn enter_in_a_comments_box_starts_a_new_line_with_the_box_on() {
    let mut w = edit_window([1280.0, 900.0]);
    set_enter(&mut w, true);
    run_command(&mut w, "window.newComment", json!({}));
    w.rest();
    type_text(&mut w, "one");
    key(&mut w, Key::Enter, Modifiers::NONE);
    type_text(&mut w, "two");
    assert!(comments(&w).is_empty(), "Enter posts nothing");
    key(&mut w, Key::Enter, ctrl());
    assert_eq!(comments(&w), ["one\ntwo"]);
}
