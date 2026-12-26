//! A list that is open in a dialog takes Escape for itself: the first Escape closes the list and leaves the dialog and what was typed in it, the next one goes to the
//! dialog. An Enter on a list's entry picks it and is not the dialog's OK.

use std::time::Duration;

use diacraft_proof::{Load, Sources};
use egui::accesskit::Role;
use egui::{Key, Modifiers, Popup};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::dialogs::enter_key::focus_on;
use crate::edit::text::editing::{drag_tile_to, edit_window, key, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, TempDir, Window, press, run_command};

fn list_is_open(w: &Window) -> bool {
    Popup::is_any_open(&w.ctx)
}

fn escape(w: &mut Window) {
    key(w, Key::Escape, Modifiers::NONE);
}

/// What the window state says under `name`: null while that dialog is closed.
fn state(w: &Window, name: &str) -> Value {
    w.state().window_state()[name].clone()
}

/// Presses the box `name`, and puts `text` in place of what it holds.
fn type_over(w: &mut Window, name: &str, text: &str) {
    press(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
}

/// Presses the list `name` and sees that it opens.
fn open_list(w: &mut Window, name: &str) {
    press(w, name);
    w.rest();
    assert!(list_is_open(w), "the list of {name} is open");
}

/// The Calendar dialog that a Month dropped on the page opens.
fn calendar_dialog() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    w.state_mut().execute("stencil.open", &json!({"id": "calendar"})).unwrap();
    assert!(w.state_mut().show_stencil("calendar"));
    w.rest();
    drag_tile_to(&mut w, "Month", 5.5, 4.5);
    assert!(!state(&w, "scheduleDialog").is_null(), "the drop opens the Calendar dialog");
    w
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

#[test]
fn escape_closes_the_month_list_of_the_calendar_dialog_and_not_the_dialog() {
    let mut w = calendar_dialog();
    type_over(&mut w, "schedule.year", "2031");
    open_list(&mut w, "schedule.month");
    escape(&mut w);
    assert!(!list_is_open(&w), "Escape closes the list");
    let dialog = state(&w, "scheduleDialog");
    assert!(!dialog.is_null(), "the dialog stays");
    assert!(dialog["params"]["year"].to_string().contains("2031"), "what was typed stands: {dialog}");
    escape(&mut w);
    assert!(state(&w, "scheduleDialog").is_null(), "the next Escape closes the dialog");
}

#[test]
fn enter_on_an_entry_of_the_month_list_picks_it_and_does_not_press_ok() {
    let mut w = calendar_dialog();
    let steps = undo_steps(&w);
    open_list(&mut w, "schedule.month");
    focus_on(&mut w, "schedule.month.item.2", "March");
    key(&mut w, Key::Enter, Modifiers::NONE);
    w.rest();
    let dialog = state(&w, "scheduleDialog");
    assert!(!dialog.is_null(), "Enter on an entry is not OK");
    assert_eq!(dialog["params"]["month"], json!(3), "{dialog}");
    assert_eq!(undo_steps(&w), steps, "nothing is built yet");
}

/// The text of the Name box of a new dictionary.
fn name_box(w: &Window) -> Option<String> {
    w.query_by_role_and_label(Role::TextInput, "Name").and_then(|node| node.value())
}

#[test]
fn escape_closes_the_language_list_of_custom_dictionaries_and_keeps_the_name_typed() {
    let mut w = edit_window([1280.0, 800.0]);
    run_command(&mut w, "window.customDictionaries", json!({}));
    press(&mut w, "dictionaries.new");
    type_text(&mut w, "Plants");
    press(&mut w, "dictionaries.create");
    w.rest();
    press(&mut w, "dictionaries.new");
    type_text(&mut w, "Parts");
    open_list(&mut w, "dictionaries.language");
    escape(&mut w);
    assert!(!list_is_open(&w), "Escape closes the list");
    assert!(w.state().custom_dictionaries_open(), "the window stays");
    assert_eq!(name_box(&w).as_deref(), Some("Parts"), "what was typed stands");
    escape(&mut w);
    assert!(w.state().custom_dictionaries_open(), "the next Escape leaves the new name");
    assert_eq!(name_box(&w), None);
    escape(&mut w);
    assert!(!w.state().custom_dictionaries_open(), "and the one after closes the window");
}

/// Registers, for the whole process, an English that lacks `teh`.
fn an_english_dictionary() {
    let tag = diacraft_engine::doc::lang::parse("en-US").unwrap();
    Sources::new(Load::Now).register(&tag, b"SET UTF-8\n", b"2\nthe\ncat\n").unwrap();
}

#[test]
fn escape_closes_the_add_words_to_list_of_spelling_and_keeps_the_word_typed() {
    an_english_dictionary();
    let mut w = edit_window([1280.0, 800.0]);
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    w.state_mut().execute("text.box", &json!({"page": page, "x": 2.0, "y": 4.0, "width": 1.8, "height": 0.6, "text": "teh cat"})).unwrap();
    w.rest();
    run_command(&mut w, "edit.select", json!({"ids": []}));
    run_command(&mut w, "dictionary.new", json!({"name": "First"}));
    run_command(&mut w, "dictionary.new", json!({"name": "Second"}));
    key(&mut w, Key::F7, Modifiers::NONE);
    w.rest();
    assert!(w.state().spelling_dialog_open(), "F7 opens the Spelling window");
    type_over(&mut w, "spelling.changeTo", "them");
    open_list(&mut w, "spelling.addTo");
    escape(&mut w);
    assert!(!list_is_open(&w), "Escape closes the list");
    assert!(w.state().spelling_dialog_open(), "the window stays");
    assert_eq!(w.state().spelling_dialog_change_to(), Some("them"), "what was typed stands");
    escape(&mut w);
    assert!(!w.state().spelling_dialog_open(), "the next Escape closes the window");
}

#[test]
fn escape_closes_the_encoding_list_of_the_data_selector_and_not_the_dialog() {
    let dir = TempDir::new("escape-selector");
    let path = dir.file("costs.csv");
    std::fs::write(&path, "ID,Name\n1,Ann\n").unwrap();
    let mut w = edit_window([1400.0, 900.0]);
    run_command(&mut w, "window.dataSelector", json!({}));
    press(&mut w, "data.selector.source.csv");
    press(&mut w, "data.selector.next");
    press(&mut w, "data.selector.file");
    type_text(&mut w, path.to_str().unwrap());
    press(&mut w, "data.selector.next");
    for _ in 0..200 {
        w.rest();
        if state(&w, "dataSelector")["page"] == json!("table") {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(state(&w, "dataSelector")["page"], json!("table"), "{}", state(&w, "dataSelector"));
    open_list(&mut w, "data.selector.encoding");
    escape(&mut w);
    assert!(!list_is_open(&w), "Escape closes the list");
    assert_eq!(state(&w, "dataSelector")["page"], json!("table"), "the dialog stays");
    escape(&mut w);
    assert!(state(&w, "dataSelector").is_null(), "the next Escape closes the dialog");
}
