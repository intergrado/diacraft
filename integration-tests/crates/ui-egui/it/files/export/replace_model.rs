//! The card Replace the Model?: it lists what a save or an export would remove from a BPMN file, and asks. The window raises it from
//! what the refusal gives it; the tests hand it that.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use diacraft_ui_egui::ExportPicker;
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;

use crate::edit::text::editing::{edit_window_with, key};
use crate::files::drawio_save_ui::{Asked, window_with as dialog_window};
use crate::support::{Rest, TempDir, Window, press};

/// The words over the list.
const WORDS: &str = "plan.bpmn holds things that DiaCraft did not open, and this save would remove them:";

/// Twenty lines of a list.
fn lines() -> Vec<String> {
    (1..=20).map(|n| format!("{n} elements that no diagram shows, line {n}")).collect()
}

/// Raises the card for a Save As to `path`.
pub(crate) fn ask_save(w: &mut Window, path: &str, lines: Vec<String>) {
    let ctx = w.ctx.clone();
    w.state_mut().ask_replace_model_for_test(&ctx, WORDS, lines, path);
    w.rest();
}

/// Raises the card for an export to `path`.
fn ask_export(w: &mut Window, path: &str) {
    let ctx = w.ctx.clone();
    w.state_mut().ask_replace_export_for_test(&ctx, WORDS, lines(), path);
    w.rest();
}

/// The card has its title, the words and every line, each read by a screen reader, and shows 12 lines of them at a time.
#[test]
fn the_card_says_its_title_the_words_and_every_line_and_shows_twelve_lines_at_a_time() {
    let asked = Asked::default();
    let mut w = dialog_window(Vec::new(), vec![], &asked);
    ask_save(&mut w, "plan.bpmn", lines());
    assert!(w.state().is_modal_open(), "nothing under the card takes the keys");
    assert!(w.query_by_label("Replace the Model?").is_some() && w.query_by_label(WORDS).is_some());
    for line in lines() {
        assert!(w.query_by_label(&line).is_some(), "{line}");
    }
    let list = w.state().element("replace_model.list").expect("the list").rect;
    let shown = lines().iter().filter(|line| list.intersects(w.get_by_label(line).rect().shrink(1.0))).count();
    assert_eq!(shown, 12, "twelve lines are on show");
    for name in ["replace_model.save_as", "replace_model.replace", "replace_model.cancel"] {
        assert!(w.state().element(name).is_some_and(|e| e.enabled), "{name}");
    }
    assert!(w.query_by_label("Save Under Another Name...").is_some(), "the default is read by its words");
}

/// Enter saves under another name, which is what the card's default does: the Save dialog is asked, and no file is written by the card.
#[test]
fn enter_saves_under_another_name() {
    let dir = TempDir::new("model-enter");
    let asked = Asked::default();
    let mut w = dialog_window(Vec::new(), vec![None], &asked);
    ask_save(&mut w, dir.file("plan.bpmn").to_str().unwrap(), lines());
    key(&mut w, Key::Enter, Modifiers::NONE);
    w.rest();
    assert!(w.state().element("replace_model.save_as").is_none(), "the card is gone");
    assert_eq!(asked.lock().unwrap().len(), 1, "the Save dialog is asked for another name");
    assert!(!dir.file("plan.bpmn").exists());
}

/// Escape and Cancel write nothing and ask nothing more.
#[test]
fn escape_and_cancel_write_nothing() {
    let dir = TempDir::new("model-cancel");
    let asked = Asked::default();
    let mut w = dialog_window(Vec::new(), vec![], &asked);
    let target = dir.file("plan.bpmn");
    for cancel in [None, Some("replace_model.cancel")] {
        ask_save(&mut w, target.to_str().unwrap(), lines());
        match cancel {
            Some(button) => press(&mut w, button),
            None => key(&mut w, Key::Escape, Modifiers::NONE),
        }
        w.rest();
        assert!(w.state().element("replace_model.cancel").is_none() && !w.state().is_modal_open(), "{cancel:?}");
    }
    assert!(asked.lock().unwrap().is_empty() && !target.exists());
}

/// Replace takes the card away and runs the save again: no dialog is asked.
#[test]
fn replace_takes_the_card_away_and_asks_no_dialog() {
    let dir = TempDir::new("model-replace");
    let asked = Asked::default();
    let mut w = dialog_window(Vec::new(), vec![], &asked);
    ask_save(&mut w, dir.file("plan.bpmn").to_str().unwrap(), vec!["1 nested lane".to_owned()]);
    press(&mut w, "replace_model.replace");
    w.rest();
    assert!(w.state().element("replace_model.replace").is_none());
    assert!(asked.lock().unwrap().is_empty(), "no other name is asked for");
}

/// The card of an export saves under another name by asking the Export dialog again.
#[test]
fn another_name_for_an_export_asks_the_export_dialog() {
    let dir = TempDir::new("model-export");
    let asked: Arc<Mutex<Vec<String>>> = Arc::default();
    let other = Arc::clone(&asked);
    let picker: ExportPicker = Arc::new(move |suggestion| {
        other.lock().unwrap().push(suggestion);
        None::<PathBuf>
    });
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_export_picker(picker));
    ask_export(&mut w, dir.file("plan.bpmn").to_str().unwrap());
    press(&mut w, "replace_model.save_as");
    w.rest();
    assert_eq!(asked.lock().unwrap().len(), 1, "the Export dialog is asked again");
    assert!(!dir.file("plan.bpmn").exists());
}
