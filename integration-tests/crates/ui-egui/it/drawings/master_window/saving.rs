//! Save with the window of a master in front: it saves the drawing, without the changes in the window, and says so first. The window is in front again when the save has ended.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use diacraft_engine::Session;
use egui::Key;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use super::{a_box, active_document, edit, windows};
use crate::drawings::strip::front;
use crate::edit::text::editing::key;
use crate::files::saving::{ctrl, ctrl_shift, window_with_save};
use crate::files::stencil_close::{document_ids, draw_a_box, press_to_the_end};
use crate::support::{Rest, TempDir, Window, press, run_command};

const LEFT_OUT: &str = "This save leaves out the changes to Box, whose window is still open.";
const HOW_TO_KEEP: &str = "Close that window and save again to keep them.";

/// A window whose Save dialog answers `dir/plan.diacraft`, on a drawing with the master Box, which is in a window of its own in front. → the window and the file.
fn behind_a_master(dir: &TempDir) -> (Window, PathBuf) {
    let path = dir.file("plan.diacraft");
    let mut w = window_with_save(&path, &Arc::new(Mutex::new(Vec::new())));
    let master = a_box(&mut w);
    edit(&mut w, master);
    (w, path)
}

/// The shapes on the page of the drawing saved at `path`, and those of its first master.
fn in_the_file(path: &Path) -> (usize, usize) {
    let mut other = Session::new();
    other.execute("file.open", &json!({"path": path})).unwrap();
    let doc = other.document().unwrap();
    (doc.pages.get(0).unwrap().shapes.len(), doc.masters.iter().next().unwrap().shapes.len())
}

/// The window of the master is in front, on its own document.
fn assert_in_front(w: &mut Window) {
    assert_eq!((front(w).1, active_document(w)), (2, "master:1".to_owned()));
    assert!(!w.state().is_modal_open() && w.state().ui_panics() == 0);
}

/// With changes in the window Ctrl+S says what the save leaves out, with OK alone. The file then holds the drawing and the master as it was, and the window has its change and its undo step.
#[test]
fn ctrl_s_says_what_it_leaves_out_and_saves_the_drawing() {
    let dir = TempDir::new("master-save");
    let (mut w, path) = behind_a_master(&dir);
    draw_a_box(&mut w);
    key(&mut w, Key::S, ctrl());
    w.get_by_label(LEFT_OUT);
    w.get_by_label(HOW_TO_KEEP);
    assert!(w.state().element("save_leaves_out.ok").is_some() && w.query_by_label("Cancel").is_none(), "OK alone");
    assert!(!path.exists(), "nothing is written before the answer");
    press_to_the_end(&mut w, "save_leaves_out.ok");
    assert_eq!(in_the_file(&path), (1, 1), "the drawing, and the master without the box");
    assert_in_front(&mut w);
    let names: Vec<String> = windows(&w).into_iter().map(|(_, title, _)| title).collect();
    assert_eq!(names, ["plan.diacraft", "*Box (Document Stencil)"]);
    assert!(w.state().notice().is_some_and(|notice| notice.contains("Saved plan.diacraft")), "{:?}", w.state().notice());
    run_command(&mut w, "edit.undo", json!({}));
    assert!(!w.state().session().is_dirty(), "the change is taken back in the window");
}

/// With no change in the window there is nothing to say. The drawing has a file by now, so no dialog comes up either.
#[test]
fn ctrl_s_says_nothing_when_the_window_has_no_changes() {
    let dir = TempDir::new("master-save-clean");
    let (mut w, path) = behind_a_master(&dir);
    key(&mut w, Key::S, ctrl());
    assert_eq!(in_the_file(&path), (1, 1), "the dialog gave the file");
    assert_in_front(&mut w);
    run_command(&mut w, "document.activate", json!({"document": "drawing"}));
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 6.0}));
    run_command(&mut w, "document.activate", json!({"document": "master:1"}));
    press(&mut w, "qat.Save");
    w.rest();
    assert_eq!(in_the_file(&path).0, 2, "the button of the Quick Access Toolbar too");
    assert_in_front(&mut w);
}

/// Save As writes the drawing under the name that is chosen, and a dialog that is called off leaves everything as it was.
#[test]
fn save_as_is_of_the_drawing_too() {
    let dir = TempDir::new("master-save-as");
    let (mut w, path) = behind_a_master(&dir);
    draw_a_box(&mut w);
    key(&mut w, Key::S, ctrl_shift());
    w.get_by_label(LEFT_OUT);
    press_to_the_end(&mut w, "save_leaves_out.ok");
    assert_eq!(in_the_file(&path), (1, 1));
    assert_in_front(&mut w);

    let mut w = crate::files::stencil_close::window(None, &Default::default());
    let master = a_box(&mut w);
    edit(&mut w, master);
    key(&mut w, Key::S, ctrl_shift());
    assert_in_front(&mut w);
    assert!(w.state().session().drawing_is_dirty() && w.state().session().drawing_path().is_none());
}

/// The file has changed on the disk meanwhile: the question about it comes up as for any save, and the window is in front again after its answer.
#[test]
fn a_question_of_the_save_is_answered_before_the_window_comes_back() {
    let dir = TempDir::new("master-save-changed");
    let (mut w, path) = behind_a_master(&dir);
    key(&mut w, Key::S, ctrl());
    std::fs::write(&path, b"changed by something else").unwrap();
    run_command(&mut w, "document.activate", json!({"document": "drawing"}));
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 6.0}));
    run_command(&mut w, "document.activate", json!({"document": "master:1"}));
    for answer in ["changed.cancel", "changed.overwrite"] {
        key(&mut w, Key::S, ctrl());
        w.get_by_label("plan.diacraft has changed on the disk.");
        press_to_the_end(&mut w, answer);
        assert_in_front(&mut w);
    }
    assert_eq!(in_the_file(&path).0, 2);
}

/// What a program saves is refused with a master in front, in the engine's words, as nobody is asked.
#[test]
fn a_program_is_refused_as_before() {
    let dir = TempDir::new("master-save-program");
    let (mut w, path) = behind_a_master(&dir);
    let words = w.state_mut().execute("file.save_as", &json!({"path": path})).unwrap_err().to_string();
    assert!(words.contains("A master window is saved with its drawing"), "{words}");
    assert_eq!((document_ids(&mut w).len(), path.exists()), (2, false));
}
