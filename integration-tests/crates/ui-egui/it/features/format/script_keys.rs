//! Ctrl+= and Ctrl+Shift+= are Subscript and Superscript while a shape's text is edited; everywhere else both zoom in,
//! and the keypad's plus zooms in a text too.

use egui::os::OperatingSystem;
use egui::{Event, Key, Modifiers};
use serde_json::json;

use crate::edit::text::editing::{edit_window, key, legacy_drop};
use crate::panes::panes::select_chars;
use crate::support::{Rest, Window, run_command};

const CTRL: Modifiers = Modifiers::COMMAND;
const CTRL_SHIFT: Modifiers = Modifiers { alt: false, ctrl: false, shift: true, mac_cmd: false, command: true };

/// A window with one rectangle at (3, 6) that holds `H2O`, selected; and its `ID`.
fn water() -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    let id = legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    run_command(&mut w, "shape.set_text", json!({"id": id, "text": "H2O"}));
    w.state_mut().select(&[id]);
    w.rest();
    (w, id)
}

/// The drawing's zoom in percent, and the scale of the interface.
fn zoom(w: &Window) -> (f64, f32) {
    (w.state().window_state()["zoomPercent"].as_f64().expect("a zoom"), w.ctx.zoom_factor())
}

fn editing(w: &Window) -> bool {
    w.state().window_state()["editingText"].as_bool().unwrap()
}

/// The position of each of the three characters of shape `id`.
fn positions(w: &mut Window, id: u32) -> [String; 3] {
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    [0, 1, 2].map(|from| {
        let asked = json!({"ids": [id], "page": page, "start": from, "end": from + 1});
        let answer = w.state_mut().execute("shape.formatting", &asked).unwrap();
        answer["shapes"][0]["position"].as_str().unwrap().to_owned()
    })
}

/// A press and release of the keypad's plus with `modifiers` held, as a desktop sends it.
fn keypad_plus(w: &mut Window, modifiers: Modifiers) {
    for pressed in [true, false] {
        w.input_mut().events.push(Event::Key { key: Key::Plus, physical_key: Some(Key::NumpadAdd), pressed, repeat: false, modifiers });
        w.step();
    }
    w.rest();
}

/// The character selected is lowered, then raised, then as it was, and nothing is zoomed.
#[test]
fn v12_ctrl_equals_lowers_and_ctrl_shift_equals_raises_the_characters_selected() {
    let (mut w, id) = water();
    select_chars(&mut w, 1, 2);
    let before = zoom(&w);

    key(&mut w, Key::Equals, CTRL);
    assert_eq!(positions(&mut w, id), ["normal", "subscript", "normal"]);
    key(&mut w, Key::Equals, CTRL_SHIFT);
    assert_eq!(positions(&mut w, id), ["normal", "superscript", "normal"], "one replaces the other");
    key(&mut w, Key::Equals, CTRL_SHIFT);
    assert_eq!(positions(&mut w, id), ["normal", "normal", "normal"], "a second press takes it away");
    key(&mut w, Key::Equals, CTRL);
    key(&mut w, Key::Equals, CTRL);
    assert_eq!(positions(&mut w, id), ["normal", "normal", "normal"], "the same for Subscript");

    assert_eq!(zoom(&w), before, "neither the drawing nor the interface is scaled");
    assert!(editing(&w), "and the text stays open");
}

/// A US layout types Ctrl+Shift+= as `+`: Superscript in a text, too.
#[test]
fn a_plus_typed_with_shift_raises_in_a_text() {
    let (mut w, id) = water();
    select_chars(&mut w, 1, 2);
    let before = zoom(&w);
    key(&mut w, Key::Plus, CTRL_SHIFT);
    assert_eq!(positions(&mut w, id), ["normal", "superscript", "normal"]);
    assert_eq!(zoom(&w), before);
}

/// With no text open the two presses zoom in, as they did, and no cell changes.
#[test]
fn with_no_text_open_both_presses_zoom_in_and_change_no_character() {
    let (mut w, id) = water();
    let revision = w.state().session().revision();
    let start = zoom(&w).0;

    key(&mut w, Key::Equals, CTRL);
    let once = zoom(&w).0;
    assert!(once > start, "Ctrl+= zooms in: {once}");
    key(&mut w, Key::Equals, CTRL_SHIFT);
    assert!(zoom(&w).0 > once, "Ctrl+Shift+= zooms in: {}", zoom(&w).0);

    assert_eq!(w.ctx.zoom_factor(), 1.0, "the interface keeps its scale");
    assert_eq!(w.state().session().revision(), revision, "no cell changes");
    assert_eq!(positions(&mut w, id), ["normal", "normal", "normal"]);
}

/// The keypad's plus is Zoom In in a text too, and changes no character.
#[test]
fn the_keypads_plus_zooms_in_while_a_text_is_edited() {
    let (mut w, id) = water();
    select_chars(&mut w, 1, 2);
    let start = zoom(&w).0;
    keypad_plus(&mut w, CTRL);
    assert!(zoom(&w).0 > start, "the drawing is zoomed: {}", zoom(&w).0);
    assert_eq!(w.ctx.zoom_factor(), 1.0);
    assert_eq!(positions(&mut w, id), ["normal", "normal", "normal"]);
    assert!(editing(&w), "and the text stays open");
}

/// On a Mac the keys are Command+= and Shift+Command+=.
#[test]
fn a_mac_lowers_and_raises_with_command() {
    let (mut w, id) = water();
    select_chars(&mut w, 1, 2);
    w.ctx.set_os(OperatingSystem::Mac);
    let command = Modifiers { mac_cmd: true, command: true, ..Modifiers::NONE };
    let before = zoom(&w);
    key(&mut w, Key::Equals, command);
    assert_eq!(positions(&mut w, id), ["normal", "subscript", "normal"]);
    key(&mut w, Key::Equals, Modifiers { shift: true, ..command });
    assert_eq!(positions(&mut w, id), ["normal", "superscript", "normal"]);
    assert_eq!(zoom(&w), before);
}
