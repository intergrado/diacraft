//! A close asks about each master window with changes by its own name, in front or behind, before the drawing it belongs to, and Save then writes the drawing, whichever of its documents was in front.

use std::path::PathBuf;

use super::*;
use crate::files::stencil_close::{a_parked_master_window_with_changes, document_ids, draw_a_box, master_heading, new_master, shapes_in_the_file};

/// A drawing saved as `plan.diacraft` and changed since, and in front a window of one of its masters in which a box was drawn. With `behind` an empty drawing is in front of them both. → the file,
/// the master's id and the window's name.
fn a_changed_master_window(w: &mut Window, dir: &TempDir, behind: bool) -> (PathBuf, Value, String) {
    let (path, master, title) = a_parked_master_window_with_changes(w, dir);
    change(w, 1);
    run_command(w, "document.activate", json!({"document": "master:1"}));
    if behind {
        beside(w);
    }
    (path, master, title)
}

/// The number of the drawing in front, and what its documents are.
fn on_view(w: &mut Window) -> (u64, Vec<String>) {
    (front(w), document_ids(w))
}

#[test]
fn save_puts_the_change_into_the_master_and_then_the_drawing_is_asked_about_and_saved() {
    for behind in [false, true] {
        let dir = TempDir::new("close-front-master-save");
        let mut w = window(None, &Asked::default());
        let (path, master, title) = a_changed_master_window(&mut w, &dir, behind);
        ask_to_close(&mut w);
        master_heading(&w, &title);
        assert_eq!(front(&w), 1, "its drawing is on view (behind: {behind})");
        assert!(!closes(&press_to_the_end(&mut w, "prompt.save")));
        heading(&w, "plan.diacraft");
        assert_eq!(on_view(&mut w), (1, vec!["drawing".to_owned()]), "the window closed with its change in the master");
        assert!(closes(&press_to_the_end(&mut w, "prompt.save")));
        assert_eq!((shapes_in_the_file(&path, &master), shapes_in(&path)), (1, 1), "the box is in the master, and the drawing's own change is saved");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

#[test]
fn dont_save_to_the_master_and_save_to_the_drawing_writes_the_drawing_without_it() {
    for behind in [false, true] {
        let dir = TempDir::new("close-front-master-dont-save");
        let mut w = window(None, &Asked::default());
        let (path, master, title) = a_changed_master_window(&mut w, &dir, behind);
        ask_to_close(&mut w);
        master_heading(&w, &title);
        assert!(!closes(&press_to_the_end(&mut w, "prompt.dont_save")));
        heading(&w, "plan.diacraft");
        assert!(closes(&press_to_the_end(&mut w, "prompt.save")), "the save is not refused for the window that was in front (behind: {behind})");
        assert_eq!((shapes_in_the_file(&path, &master), shapes_in(&path)), (0, 1));
    }
}

#[test]
fn cancel_at_the_drawings_question_leaves_both_open_as_they_were() {
    for behind in [false, true] {
        let dir = TempDir::new("close-front-master-cancel");
        let mut w = window(None, &Asked::default());
        let (_, _, title) = a_changed_master_window(&mut w, &dir, behind);
        ask_to_close(&mut w);
        press_to_the_end(&mut w, "prompt.dont_save");
        heading(&w, "plan.diacraft");
        assert!(!closes(&press_to_the_end(&mut w, "prompt.cancel")));
        assert_eq!(on_view(&mut w), (1, vec!["drawing".to_owned(), "master:1".to_owned()]));
        assert!(w.state().session().is_dirty(), "the master window is in front still, with its change");
        ask_to_close(&mut w);
        master_heading(&w, &title);
    }
}

/// Don't Save was said to the master window, and then the drawing's Save is called off in its dialog: the program stays open, and so the window has its change still.
#[test]
fn a_save_dialog_that_is_called_off_loses_no_change_of_the_master_window() {
    let mut w = window(None, &Asked::default());
    let (master, _) = new_master(&mut w, None);
    run_command(&mut w, "master.edit", json!({"master": master}));
    draw_a_box(&mut w);
    ask_to_close(&mut w);
    press_to_the_end(&mut w, "prompt.dont_save");
    heading(&w, "Drawing1");
    assert!(!closes(&press_to_the_end(&mut w, "prompt.save")), "the dialog gave no file");
    assert_eq!(document_ids(&mut w), ["drawing", "master:1"]);
    run_command(&mut w, "document.activate", json!({"document": "master:1"}));
    assert!(w.state().session().is_dirty());
}

/// A drawing behind with a master window and a stencil that have changes, and none of its own: it comes to the front, and each is asked about by its name.
#[test]
fn a_hidden_drawing_s_master_window_and_stencil_are_asked_about() {
    let dir = TempDir::new("close-hidden-parts");
    let mut w = window(None, &Asked::default());
    let (path, master, title) = a_parked_master_window_with_changes(&mut w, &dir);
    unsaved_stencil(&mut w);
    beside(&mut w);
    assert_eq!(drawings(&w), [(1, false), (2, false)], "neither drawing has changes of its own");
    let sent = ask_to_close(&mut w);
    assert!(sent.contains(&ViewportCommand::CancelClose), "{sent:?}");
    master_heading(&w, &title);
    assert_eq!(front(&w), 1);
    assert!(!closes(&press_to_the_end(&mut w, "prompt.dont_save")));
    heading(&w, "Stencil1");
    assert!(closes(&press_to_the_end(&mut w, "prompt.dont_save")));
    assert_eq!(shapes_in_the_file(&path, &master), 0);
}

/// File > Close of one drawing asks about its parts as the close of the program does.
#[test]
fn file_close_asks_about_the_drawings_master_window_and_stencil() {
    let dir = TempDir::new("file-close-parts");
    let mut w = window(None, &Asked::default());
    beside(&mut w);
    let (_, _, title) = a_changed_master_window(&mut w, &dir, false);
    unsaved_stencil(&mut w);
    file_close(&mut w);
    master_heading(&w, &title);
    press_to_the_end(&mut w, "prompt.dont_save");
    for name in ["plan.diacraft", "Stencil1"] {
        heading(&w, name);
        w.get_by_label(DRAWING_WORDS);
        press_to_the_end(&mut w, "prompt.dont_save");
    }
    assert!(!w.state().prompt_open());
    assert_eq!(drawings(&w), [(1, false)]);
}
