//! Closing with several drawings open: the program asks about each one that has changes, on view, and closes nothing before the last answer; File > Close and Close Window close one drawing; a program
//! is refused in words over changes.

mod master_windows;
mod no_drawing;

use std::path::Path;

use diacraft_engine::Session;
use diacraft_testkit::fixtures::landscape_session;
use egui::{Key, ViewportCommand};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::text::editing::{key, type_text};
use crate::files::saving::ctrl;
use crate::files::stencil_close::{Asked, ask_to_close, closes, heading, press_to_the_end, unsaved_stencil, window};
use crate::support::{Rest, TempDir, Window, click, press, run_command};

/// The words of the card while the program closes, and while one drawing does.
const PROGRAM_WORDS: &str = "DiaCraft is closing. Changes that are not saved will be lost.";
const DRAWING_WORDS: &str = "The drawing is closing. Changes that are not saved will be lost.";

/// The open drawings in the order of the row: the number of each, and whether it has changes that are not saved.
fn drawings(w: &Window) -> Vec<(u64, bool)> {
    let state = w.state().window_state();
    let list = state["drawings"]["list"].as_array().unwrap();
    list.iter().map(|d| (d["drawing"].as_u64().unwrap(), d["unsaved"].as_bool().unwrap())).collect()
}

/// The number of the drawing in front.
fn front(w: &Window) -> u64 {
    w.state().window_state()["drawings"]["active"].as_u64().unwrap()
}

/// Opens an empty drawing beside the others, in front.
fn beside(w: &mut Window) {
    w.state_mut().open_beside(landscape_session()).unwrap();
    w.rest();
}

/// Brings the drawing of the window `view` to the front.
fn show(w: &mut Window, view: u64) {
    run_command(w, "window.showView", json!({"view": view}));
}

/// Drops `count` rectangles on the page of the drawing in front.
fn change(w: &mut Window, count: usize) {
    for place in 0..count {
        run_command(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0 + place as f64, "y": 3.0}));
    }
}

/// The shapes on the first page of the drawing in front; `None` with no drawing open.
fn shapes(w: &Window) -> Option<usize> {
    w.state().session().document().map(|doc| doc.pages.get(0).unwrap().shapes.len())
}

/// The shapes on the first page of the drawing saved at `path`.
fn shapes_in(path: &Path) -> usize {
    let mut other = Session::new();
    other.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    other.document().unwrap().pages.get(0).unwrap().shapes.len()
}

/// Puts one shape in the drawing in front and saves it as `dir/plan.diacraft`. → the shape's `ID`.
fn saved_with_a_shape(w: &mut Window, dir: &TempDir) -> u32 {
    change(w, 1);
    run_command(w, "file.save_as", json!({"path": dir.file("plan.diacraft").to_str().unwrap()}));
    w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id
}

/// The card asks about the drawing `number`, named `name`, which is on view with `count` shapes.
fn assert_asks_about(w: &Window, (number, name, count): (u64, &str, usize)) {
    heading(w, name);
    assert_eq!((front(w), shapes(w)), (number, Some(count)), "{name} is on view");
    assert!(w.state().window_state()["backstage"].is_null(), "and nothing hides it");
}

/// Two drawings with one shape and with two, the second in front, in a window whose Save dialog answers `dir/<the name it was asked with>`.
fn two_changed(dir: &TempDir, asked: &Asked) -> Window {
    let mut w = window(Some(dir.path().to_path_buf()), asked);
    change(&mut w, 1);
    beside(&mut w);
    change(&mut w, 2);
    w
}

/// Presses Close in the rail of the File view.
fn file_close(w: &mut Window) -> Vec<ViewportCommand> {
    run_command(w, "window.backstage", json!({"page": "Home"}));
    press_to_the_end(w, "backstage.Close")
}

// ------------------------------------------------------------------------------------------------------------------------------ closing the program

#[test]
fn closing_the_program_asks_about_each_unsaved_drawing() {
    let (dir, asked) = (TempDir::new("close-each-drawing"), Asked::default());
    let mut w = window(Some(dir.path().to_path_buf()), &asked);
    change(&mut w, 1);
    beside(&mut w);
    beside(&mut w);
    change(&mut w, 2);
    show(&mut w, 2);
    let sent = ask_to_close(&mut w);
    assert!(sent.contains(&ViewportCommand::CancelClose), "the close is held back: {sent:?}");
    assert_asks_about(&w, (1, "Drawing1", 1));
    w.get_by_label(PROGRAM_WORDS);
    assert!(!closes(&press_to_the_end(&mut w, "prompt.save")), "not before the last answer");
    assert_asks_about(&w, (3, "Drawing3", 2));
    assert!(closes(&press_to_the_end(&mut w, "prompt.save")), "two drawings had changes: two questions");
    assert_eq!((shapes_in(&dir.file("Drawing1.diacraft")), shapes_in(&dir.file("Drawing3.diacraft"))), (1, 2), "each in its own file");
    assert_eq!(asked.lock().unwrap().iter().map(|r| r.name.clone()).collect::<Vec<_>>(), ["Drawing1.diacraft", "Drawing3.diacraft"]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// The one in front is asked about first, wherever it is in the row, and then the others in the order of the row. The File view that the close was asked for from does not hide them.
#[test]
fn the_drawing_in_front_is_asked_about_first_and_then_the_row() {
    let mut w = window(None, &Asked::default());
    change(&mut w, 1);
    beside(&mut w);
    change(&mut w, 2);
    beside(&mut w);
    change(&mut w, 3);
    show(&mut w, 2);
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    ask_to_close(&mut w);
    heading(&w, "Drawing2");
    assert!(!closes(&press_to_the_end(&mut w, "prompt.dont_save")));
    assert_asks_about(&w, (1, "Drawing1", 1));
    assert!(!closes(&press_to_the_end(&mut w, "prompt.dont_save")));
    assert_asks_about(&w, (3, "Drawing3", 3));
    assert!(closes(&press_to_the_end(&mut w, "prompt.dont_save")));
}

#[test]
fn cancel_at_the_second_question_keeps_both() {
    let (dir, asked) = (TempDir::new("close-cancel-second"), Asked::default());
    let mut w = two_changed(&dir, &asked);
    ask_to_close(&mut w);
    assert_asks_about(&w, (2, "Drawing2", 2));
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_asks_about(&w, (1, "Drawing1", 1));
    assert!(!closes(&press_to_the_end(&mut w, "prompt.cancel")));
    assert!(!w.state().prompt_open());
    assert_eq!(drawings(&w), [(1, true), (2, true)], "both are open with their changes, also the one that was answered for");
    // A new close asks again from the start.
    assert!(!closes(&ask_to_close(&mut w)));
    assert_asks_about(&w, (1, "Drawing1", 1));
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_asks_about(&w, (2, "Drawing2", 2));
    assert!(closes(&press_to_the_end(&mut w, "prompt.dont_save")));
    assert!(asked.lock().unwrap().is_empty() && std::fs::read_dir(dir.path()).unwrap().count() == 0, "nothing was written");
}

#[test]
fn dont_save_to_one_drawing_says_nothing_about_another() {
    let (dir, asked) = (TempDir::new("close-dont-save-one"), Asked::default());
    let mut w = two_changed(&dir, &asked);
    ask_to_close(&mut w);
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_asks_about(&w, (1, "Drawing1", 1));
    assert!(closes(&press_to_the_end(&mut w, "prompt.save")));
    assert_eq!(shapes_in(&dir.file("Drawing1.diacraft")), 1);
    assert!(!dir.file("Drawing2.diacraft").exists(), "the one that was let go has no file");
}

/// A folder that takes no new file is what a read-only disk or share is to a save.
#[cfg(unix)]
#[test]
fn a_save_that_fails_at_the_close_keeps_the_program_open() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new("close-save-fails");
    let path = dir.file("plan.diacraft");
    let mut w = window(None, &Asked::default());
    saved_with_a_shape(&mut w, &dir);
    change(&mut w, 1);
    beside(&mut w);
    change(&mut w, 2);
    let set_mode = |mode| std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(mode)).unwrap();
    set_mode(0o555);
    if std::fs::write(dir.file("probe"), b"").is_ok() {
        set_mode(0o755);
        eprintln!("skipped: this user can write into a folder with no write permission");
        return;
    }
    ask_to_close(&mut w);
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_asks_about(&w, (1, "plan.diacraft", 2));
    let sent = press_to_the_end(&mut w, "prompt.save");
    set_mode(0o755);
    assert!(!closes(&sent), "the program stays: {sent:?}");
    let said = w.state().open_error().expect("the refusal is shown").to_owned();
    assert!(said.contains("plan.diacraft was not saved"), "{said}");
    assert_eq!((drawings(&w), shapes_in(&path)), (vec![(1, true), (2, true)], 1), "both keep their changes, and the file is as it was");
    // The Don't Save given to the other is not kept for the next close.
    ask_to_close(&mut w);
    assert_asks_about(&w, (1, "plan.diacraft", 2));
    press_to_the_end(&mut w, "prompt.save");
    assert_asks_about(&w, (2, "Drawing2", 2));
}

/// No drawing is switched under a dialog, so a close that has to ask about one behind says so and asks about none: an answer for the one in front would be given in vain.
#[test]
fn a_dialog_holds_the_close_back_while_a_drawing_behind_has_changes() {
    for front_changed in [false, true] {
        let mut w = window(None, &Asked::default());
        change(&mut w, 1);
        beside(&mut w);
        change(&mut w, usize::from(front_changed));
        run_command(&mut w, "window.zoomDialog", json!({}));
        let sent = ask_to_close(&mut w);
        assert!(sent.contains(&ViewportCommand::CancelClose) && !closes(&sent), "{sent:?}");
        assert!(!w.state().prompt_open());
        assert_eq!(w.state().notice(), Some("Finish or close what is open first."));
        assert_eq!(drawings(&w), [(1, true), (2, front_changed)]);
        run_command(&mut w, "window.zoomDialog", json!({"close": true}));
        ask_to_close(&mut w);
        assert!(w.state().prompt_open(), "with the dialog gone it asks");
    }
}

/// What is typed in a field of a pane is not in the drawing until the field is left. A close leaves it, as a click elsewhere does, and finds the change.
#[test]
fn a_value_typed_in_a_pane_is_asked_about() {
    let dir = TempDir::new("close-typed-value");
    let mut w = window(None, &Asked::default());
    let shape = saved_with_a_shape(&mut w, &dir);
    run_command(&mut w, "edit.select", json!({"ids": [shape]}));
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
    let width = w.state().element("pane.size.width").unwrap().rect.center();
    click(&mut w, width);
    key(&mut w, Key::A, ctrl());
    type_text(&mut w, "4.5");
    assert!(!w.state().is_dirty(), "the drawing does not have it yet");
    let sent = ask_to_close(&mut w);
    assert!(!closes(&sent) && w.state().prompt_open(), "{sent:?}");
    heading(&w, "plan.diacraft");
}

// ------------------------------------------------------------------------------------------------------------------------------ closing one drawing

#[test]
fn file_close_asks_and_closes_one_drawing() {
    let (dir, asked) = (TempDir::new("file-close"), Asked::default());
    let mut w = two_changed(&dir, &asked);
    file_close(&mut w);
    heading(&w, "Drawing2");
    w.get_by_label(DRAWING_WORDS);
    press_to_the_end(&mut w, "prompt.cancel");
    assert_eq!((drawings(&w), front(&w)), (vec![(1, true), (2, true)], 2), "Cancel closes nothing");
    file_close(&mut w);
    let sent = press_to_the_end(&mut w, "prompt.save");
    assert!(!closes(&sent), "the program stays: {sent:?}");
    assert!(!w.state().prompt_open(), "and the other drawing is not asked about");
    assert_eq!((drawings(&w), front(&w), shapes(&w)), (vec![(1, true)], 1, Some(1)), "the drawing that was in front before is on view");
    assert!(w.state().window_state()["backstage"].is_null(), "and the File view gives way to it");
    assert_eq!(shapes_in(&dir.file("Drawing2.diacraft")), 2);

    file_close(&mut w);
    heading(&w, "Drawing1");
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_eq!(shapes(&w), None, "no drawing is open");
    assert!(!dir.file("Drawing1.diacraft").exists());
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_drawing_with_nothing_to_save_closes_with_no_question() {
    let mut w = window(None, &Asked::default());
    change(&mut w, 1);
    beside(&mut w);
    let sent = file_close(&mut w);
    assert!(!w.state().prompt_open() && !closes(&sent), "{sent:?}");
    assert_eq!((drawings(&w), front(&w)), (vec![(1, true)], 1));
}

/// The cross of a tab and the Close Window rows close the window, and with the last window of a drawing the drawing, after its question.
#[test]
fn close_window_closes_the_drawing_with_its_last_window() {
    let mut w = window(None, &Asked::default());
    beside(&mut w);
    change(&mut w, 1);
    run_command(&mut w, "window.newView", json!({}));
    let views = |w: &Window| w.state().window_state()["drawings"]["list"].as_array().unwrap().last().unwrap()["views"].clone();
    assert_eq!(views(&w), json!([2, 3]));
    press(&mut w, "view-tab.3.close");
    assert_eq!((views(&w), w.state().prompt_open()), (json!([2]), false), "a window closes with no question");
    press(&mut w, "status.switch_windows");
    press(&mut w, "status.close_window");
    heading(&w, "Drawing2");
    w.get_by_label(DRAWING_WORDS);
    press_to_the_end(&mut w, "prompt.cancel");
    assert_eq!(views(&w), json!([2]), "Cancel keeps the window");
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    press(&mut w, "ribbon.View.WindowSwitchWindowsMenuWord");
    press(&mut w, "menu.WindowCloseWindow");
    heading(&w, "Drawing2");
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_eq!((drawings(&w), front(&w)), (vec![(1, false)], 1));
}

// ------------------------------------------------------------------------------------------------------------------------------ a program

/// What `window.closeDrawing` with `params` is refused with.
fn refusal(w: &mut Window, params: Value) -> String {
    let words = w.state_mut().execute("window.closeDrawing", &params).unwrap_err().to_string();
    w.rest();
    words
}

#[test]
fn a_programs_close_over_changes_is_refused_in_words() {
    let mut w = window(None, &Asked::default());
    change(&mut w, 1);
    beside(&mut w);
    let words = refusal(&mut w, json!({"drawing": 1}));
    assert!(words.contains("Drawing1 has changes that are not saved: save it first, or send `discard`: true"), "{words}");
    assert!(!w.state().prompt_open(), "nobody is asked");
    assert_eq!((drawings(&w), front(&w)), (vec![(1, true), (2, false)], 2), "and nothing moved");
    unsaved_stencil(&mut w);
    let words = refusal(&mut w, json!({}));
    assert!(words.contains("Stencil1 has changes that are not saved"), "a stencil of the drawing counts: {words}");
}

/// Text in an open box is not in the drawing yet, and a close would lose it all the same. The refusal leaves the box as it is.
#[test]
fn a_programs_close_counts_the_text_that_is_being_typed() {
    let dir = TempDir::new("close-typing");
    let mut w = window(None, &Asked::default());
    let shape = saved_with_a_shape(&mut w, &dir);
    run_command(&mut w, "window.editText", json!({"id": shape}));
    type_text(&mut w, "abc");
    assert!(!w.state().is_dirty());
    let words = refusal(&mut w, json!({}));
    assert!(words.contains("plan.diacraft has changes that are not saved"), "{words}");
    assert_eq!(w.state().window_state()["editingText"], true);
}

#[test]
fn a_programs_close_names_an_open_drawing() {
    let mut w = window(None, &Asked::default());
    let words = refusal(&mut w, json!({"drawing": 9}));
    assert!(words.contains("No drawing 9 is open: the window's state lists them under drawings."), "{words}");
    let words = refusal(&mut w, json!({"drawing": "one"}));
    assert!(words.contains("`drawing` must be a whole number"), "{words}");
    let words = refusal(&mut w, json!({"discard": "yes"}));
    assert!(words.contains("`discard` must be true or false"), "{words}");
    assert_eq!(drawings(&w), [(1, false)]);
}

#[test]
fn with_discard_it_closes() {
    let mut w = window(None, &Asked::default());
    change(&mut w, 1);
    beside(&mut w);
    change(&mut w, 2);
    run_command(&mut w, "window.closeDrawing", json!({"drawing": 1, "discard": true}));
    assert_eq!((drawings(&w), front(&w), shapes(&w)), (vec![(2, true)], 2, Some(2)), "one behind goes, and the front stays on view");
    run_command(&mut w, "window.closeDrawing", json!({"discard": true}));
    assert_eq!(shapes(&w), None);
    let words = refusal(&mut w, json!({"discard": true}));
    assert!(words.contains("no document open"), "{words}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Without a drawing named, one with nothing to save closes: the one in front.
#[test]
fn a_programs_close_of_a_saved_drawing_needs_no_discard() {
    let mut w = window(None, &Asked::default());
    beside(&mut w);
    run_command(&mut w, "window.closeDrawing", json!({}));
    assert_eq!((drawings(&w), front(&w)), (vec![(1, false)], 1));
}

/// A program closes nothing under a question that the person has to answer.
#[test]
fn a_programs_close_waits_for_the_question_that_is_up() {
    let mut w = window(None, &Asked::default());
    beside(&mut w);
    change(&mut w, 1);
    ask_to_close(&mut w);
    let words = refusal(&mut w, json!({"discard": true}));
    assert!(words.contains("Finish or close what is open first."), "{words}");
    assert!(w.state().prompt_open());
    assert_eq!(drawings(&w).len(), 2);
}
