//! What the recovery list holds of a drawing that is closed without saving, and what a copy of a kind this build does not know does there. Every window has a store in a folder of its
//! own, a profile in memory and the clock of the tests.

use std::path::{Path, PathBuf};
use std::time::Duration;

use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::prefs_host::{LocaleSource, Profile, WindowPrefs};
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use super::{a_changed_drawing_behind_a_master_window, click_on};
use crate::edit::text::editing::key;
use crate::files::recovery_start::{card_open, close_the_window, copies, copies_on_disk, leave_a_copy, let_the_interval_pass, shapes_on_view, start};
use crate::support::{Rest, TempDir, Window, call, controlled_with, press, run_command};

/// The words a copy of a newer build is refused with.
const NEWER: &str = "This copy was made by a newer DiaCraft. Open it there.";

/// The words under the list's second part.
const CLOSED: &str = "Closed without saving";

/// The folder of the only copy under `root`.
fn the_folder(root: &Path) -> PathBuf {
    let mut found = std::fs::read_dir(root).unwrap().flatten().filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()));
    let first = found.next().expect("a copy's folder").path();
    assert!(found.next().is_none(), "there is more than one copy");
    first
}

/// Rewrites the details beside the drawing of the only copy under `root`.
fn edit_details(root: &Path, edit: impl FnOnce(&mut serde_json::Map<String, Value>)) {
    let path = the_folder(root).join("drawing.json");
    let mut details: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    edit(details.as_object_mut().unwrap());
    std::fs::write(path, serde_json::to_vec(&details).unwrap()).unwrap();
}

/// A copy that 0.3.0 wrote has no `kind`: it is a drawing's and opens as one. A copy that is written now says its kind.
#[test]
fn a_copy_without_a_kind_opens_as_a_drawing() {
    let root = TempDir::new("kind-none");
    leave_a_copy(root.path());
    edit_details(root.path(), |details| {
        assert_eq!(details.remove("kind"), Some(json!("drawing")), "a copy says its kind");
    });
    let mut w = start(root.path());
    press(&mut w, "recovery.open.0");
    w.rest();
    assert_eq!(shapes_on_view(&w), 1, "the copy is opened as a drawing");
}

/// A copy of a kind that this build does not know keeps its row, with its title, and Open says why it cannot: nothing is read, and Discard takes it away.
#[test]
fn a_copy_of_another_kind_is_refused_in_words_and_can_be_discarded() {
    for kind in ["notebook".to_owned(), "x".repeat(300)] {
        let root = TempDir::new("kind-other");
        leave_a_copy(root.path());
        edit_details(root.path(), |details| {
            details.insert("kind".to_owned(), json!(kind));
        });
        let mut w = start(root.path());
        assert_eq!(copies(&w), 1, "the copy is a row");
        press(&mut w, "recovery.open.0");
        w.rest();
        w.get_by_label(NEWER);
        assert!(card_open(&w), "the card stays");
        assert_eq!(shapes_on_view(&w), 0, "nothing was opened");
        assert_eq!(copies(&w), 1, "and the copy stays");
        press(&mut w, "recovery.discard.0");
        w.rest();
        assert_eq!(copies(&w), 0, "Discard takes it away");
    }
}

/// Drops a rectangle on the drawing in front.
fn change(w: &mut Window) {
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}));
}

/// Opens an empty drawing beside the others, in front.
fn beside(w: &mut Window) {
    w.state_mut().open_beside(landscape_session()).unwrap();
    w.rest();
}

/// The person closes the program and answers Don't Save `times` times, and the program ends.
fn end_without_saving(w: &mut Window, times: usize) {
    close_the_window(w);
    w.rest();
    for _ in 0..times {
        press(w, "prompt.dont_save");
        w.rest();
    }
    eframe::App::on_exit(w.state_mut());
}

/// How many versions of drawings closed without saving the list holds.
fn kept(w: &Window) -> u64 {
    w.state().window_state()["recovery"]["kept"].as_u64().unwrap()
}

/// How many folders of copies under `root` are marked as closed without saving.
fn marks(root: &Path) -> usize {
    let folders = std::fs::read_dir(root).unwrap().flatten().filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()));
    folders.filter(|entry| entry.path().join("closed").exists()).count()
}

/// Opens the list of recovery copies.
fn list_them(w: &mut Window) {
    run_command(w, "window.recover", json!({}));
    w.rest();
}

/// Ticks or clears the box of the Save page of the Options dialog, and presses OK.
fn press_the_box(w: &mut Window) {
    run_command(w, "window.options", json!({"tab": "Save"}));
    w.rest();
    press(w, "options.keepLastVersion");
    press(w, "options.ok");
    w.rest();
}

/// A drawing closed without saving is had back as it was a moment before, with no interval gone by: one row under Closed without saving, of which a start says nothing.
#[test]
fn dont_save_keeps_the_last_change() {
    let root = TempDir::new("keep-last");
    let mut w = start(root.path());
    change(&mut w);
    end_without_saving(&mut w, 1);
    drop(w);
    let mut again = start(root.path());
    assert_eq!(kept(&again), 1, "one version is kept");
    assert_eq!(copies(&again), 1, "and nothing else");
    assert!(!card_open(&again), "a start says nothing of it");
    let row = &again.state().window_state()["recovery"]["rows"][0];
    assert!(row["closed"].is_string(), "the row says when it was closed: {row}");
    assert_eq!(row["kind"], "drawing", "and what it is of");
    assert_eq!(row.as_object().map(serde_json::Map::len), Some(2), "and names no drawing and no file: {row}");
    list_them(&mut again);
    again.get_by_label(CLOSED);
    press(&mut again, "recovery.open.0");
    again.rest();
    assert_eq!(shapes_on_view(&again), 1, "the last change is there");
    assert!(again.state().display_name().contains("(Recovered)"), "{}", again.state().display_name());
}

/// Nothing is let go before the last question is answered: Cancel at a later one keeps everything, and nothing is filed as closed.
#[test]
fn cancel_at_the_second_question_keeps_nothing() {
    let root = TempDir::new("keep-cancel");
    let mut w = start(root.path());
    change(&mut w);
    beside(&mut w);
    change(&mut w);
    close_the_window(&mut w);
    w.rest();
    press(&mut w, "prompt.dont_save");
    w.rest();
    press(&mut w, "prompt.cancel");
    w.rest();
    assert_eq!((marks(root.path()), kept(&w)), (0, 0), "both drawings are open, and nothing is kept");
    end_without_saving(&mut w, 2);
    drop(w);
    assert_eq!(kept(&start(root.path())), 2, "and each is kept when both are let go");
}

/// Save at the question keeps no version: the file has the drawing.
#[test]
fn save_keeps_nothing() {
    let (root, files) = (TempDir::new("keep-save"), TempDir::new("keep-save-files"));
    let mut w = start(root.path());
    run_command(&mut w, "file.save_as", json!({"path": files.file("plan.diacraft")}));
    change(&mut w);
    close_the_window(&mut w);
    w.rest();
    press(&mut w, "prompt.save");
    w.rest();
    eframe::App::on_exit(w.state_mut());
    drop(w);
    let again = start(root.path());
    assert_eq!((copies(&again), kept(&again)), (0, 0));
}

/// A change that was undone back to the file is no change: nothing is asked and nothing is kept.
#[test]
fn a_drawing_undone_to_its_file_keeps_nothing() {
    let (root, files) = (TempDir::new("keep-undone"), TempDir::new("keep-undone-files"));
    let mut w = start(root.path());
    run_command(&mut w, "file.save_as", json!({"path": files.file("plan.diacraft")}));
    change(&mut w);
    run_command(&mut w, "edit.undo", json!({}));
    assert!(!w.state().is_dirty());
    end_without_saving(&mut w, 0);
    drop(w);
    let again = start(root.path());
    assert_eq!((copies(&again), kept(&again)), (0, 0));
}

/// The box is ticked at first, and clear, Don't Save removes the copy as it did before and keeps nothing.
#[test]
fn with_the_box_clear_dont_save_keeps_nothing() {
    let root = TempDir::new("keep-box-clear");
    let mut w = start(root.path());
    run_command(&mut w, "window.keepLastVersion", json!({"on": false}));
    change(&mut w);
    let_the_interval_pass(&mut w);
    assert_eq!(copies_on_disk(root.path()), 1);
    end_without_saving(&mut w, 1);
    assert_eq!(copies_on_disk(root.path()), 0);
}

/// The question says what Don't Save does, and says what it loses when the box is clear.
#[test]
fn the_question_says_what_is_kept() {
    let root = TempDir::new("keep-words");
    let mut w = start(root.path());
    change(&mut w);
    close_the_window(&mut w);
    w.rest();
    w.get_by_label("DiaCraft is closing. Without saving, DiaCraft keeps this version for 7 days under File, Recover.");
    press(&mut w, "prompt.cancel");
    w.rest();
    run_command(&mut w, "window.keepLastVersion", json!({"on": false}));
    close_the_window(&mut w);
    w.rest();
    w.get_by_label("DiaCraft is closing. Changes that are not saved will be lost.");
}

/// Closing one drawing while the program goes on says where its last version is.
#[test]
fn closing_one_drawing_says_where_its_version_is() {
    let root = TempDir::new("keep-one");
    let mut w = start(root.path());
    beside(&mut w);
    change(&mut w);
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    press(&mut w, "backstage.Close");
    w.rest();
    press(&mut w, "prompt.dont_save");
    w.rest();
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert!(said.starts_with("Closed ") && said.ends_with(" without saving. File, Recover keeps it for 7 days."), "{said}");
    assert_eq!(kept(&w), 1, "the list has it while the window is open");
    assert!(!card_open(&w), "and no card opens by itself");
}

/// Three drawings let go at the end of the program are three rows.
#[test]
fn the_program_ends_with_three_unsaved_drawings() {
    let root = TempDir::new("keep-three");
    let mut w = start(root.path());
    change(&mut w);
    for _ in 0..2 {
        beside(&mut w);
        change(&mut w);
    }
    end_without_saving(&mut w, 3);
    drop(w);
    let again = start(root.path());
    assert_eq!((copies(&again), kept(&again)), (3, 3));
}

/// Another window holds the store longer than the program waits: the program ends, the copies that are there are filed as closed, and no half of a version is left.
#[test]
fn a_store_that_is_held_stops_no_end_of_the_program() {
    let root = TempDir::new("keep-held");
    let mut w = start(root.path());
    change(&mut w);
    let_the_interval_pass(&mut w);
    for _ in 0..2 {
        beside(&mut w);
        change(&mut w);
    }
    w.rest();
    let there = copies_on_disk(root.path());
    assert!(there > 0, "the interval wrote a copy");
    let lock = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(root.path().join("recovery.lock")).unwrap();
    lock.lock().unwrap();
    w.state_mut().set_recovery_keep_wait(Duration::from_millis(50));
    end_without_saving(&mut w, 3);
    while w.state().recovery_keeping() {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!((copies_on_disk(root.path()), marks(root.path())), (there, there));
}

/// A version of eight days ago goes at the next start.
#[test]
fn a_start_takes_away_a_version_of_eight_days() {
    let root = TempDir::new("keep-old");
    let mut w = start(root.path());
    change(&mut w);
    end_without_saving(&mut w, 1);
    drop(w);
    let eight_days_ago = jiff::Timestamp::now().checked_sub(jiff::SignedDuration::from_hours(8 * 24)).unwrap();
    std::fs::write(the_folder(root.path()).join("closed"), eight_days_ago.to_string()).unwrap();
    let again = start(root.path());
    assert_eq!(copies(&again), 0);
    assert_eq!(copies_on_disk(root.path()), 0);
}

/// A program that discards a drawing keeps its version as a person does.
#[test]
fn a_program_that_discards_is_kept_too() {
    let root = TempDir::new("keep-program");
    let mut w = start(root.path());
    beside(&mut w);
    change(&mut w);
    run_command(&mut w, "window.closeDrawing", json!({"discard": true}));
    w.rest();
    assert_eq!(kept(&w), 1);
}

/// A program's New puts another drawing in the place of the one in front, with its changes: their last version is kept.
#[test]
fn a_drawing_that_a_program_replaces_is_kept() {
    let root = TempDir::new("keep-replaced");
    let mut w = start(root.path());
    change(&mut w);
    run_command(&mut w, "file.new", json!({}));
    w.rest();
    assert_eq!(kept(&w), 1);
    list_them(&mut w);
    press(&mut w, "recovery.open.0");
    w.rest();
    assert_eq!(shapes_on_view(&w), 1);
}

/// A program that quits answered no question: the copy is a crash's, offered at the next start.
#[test]
fn a_program_that_quits_is_a_crash_copy_as_today() {
    let root = TempDir::new("keep-quit");
    let prefs = Profile::<WindowPrefs>::in_memory(LocaleSource::Fixed(None));
    let (mut w, tx) = controlled_with(|app| app.with_prefs(prefs).with_recovery(root.path().to_path_buf()));
    run_command(&mut w, "file.new", json!({}));
    change(&mut w);
    let_the_interval_pass(&mut w);
    call(&mut w, &tx, "app.quit", json!({})).expect("app.quit answers");
    w.advance(Duration::from_secs(5));
    w.step();
    close_the_window(&mut w);
    eframe::App::on_exit(w.state_mut());
    drop(w);
    let again = start(root.path());
    assert_eq!((copies(&again), kept(&again)), (1, 0));
    assert!(card_open(&again), "it is offered as after a crash");
}

/// Don't Save at the window's close with a master window in front: the drawing behind it, which has changes, is kept.
#[test]
fn the_drawing_behind_a_master_window_is_kept() {
    let (root, own) = (TempDir::new("keep-master"), TempDir::new("keep-master-drawing"));
    let mut w = a_changed_drawing_behind_a_master_window(root.path(), own.path());
    close_the_window(&mut w);
    w.rest();
    click_on(&mut w, "prompt.dont_save");
    eframe::App::on_exit(w.state_mut());
    drop(w);
    let again = start(root.path());
    assert_eq!((copies(&again), kept(&again)), (1, 1));
}

/// A crash's copy and a version closed without saving, in a window that starts: the card of the crash is put off with Later.
fn one_of_each(root: &Path) -> Window {
    leave_a_copy(root);
    let mut w = start(root);
    press(&mut w, "recovery.later");
    change(&mut w);
    end_without_saving(&mut w, 1);
    drop(w);
    start(root)
}

/// Discard All under the second part asks, and takes the kept versions and nothing else.
#[test]
fn discard_all_asks_and_leaves_the_copies_of_a_crash() {
    let root = TempDir::new("keep-discard-all");
    let mut w = one_of_each(root.path());
    assert_eq!((copies(&w), kept(&w)), (2, 1));
    press(&mut w, "recovery.discardAll");
    w.get_by_label("Discard all kept versions?");
    press(&mut w, "recovery.ask.cancel");
    w.rest();
    assert_eq!(kept(&w), 1, "Cancel takes nothing");
    press(&mut w, "recovery.discardAll");
    press(&mut w, "recovery.ask.discard");
    w.rest();
    assert_eq!((copies(&w), kept(&w)), (1, 0), "the copy of the crash stays");
    assert!(card_open(&w), "and the card with it");
}

/// Clearing the box asks what becomes of the versions that are kept: Keep leaves them, Remove takes them.
#[test]
fn clearing_the_box_asks_remove_or_keep() {
    let root = TempDir::new("keep-clear");
    let mut w = start(root.path());
    change(&mut w);
    end_without_saving(&mut w, 1);
    drop(w);
    let mut w = start(root.path());
    press_the_box(&mut w);
    w.get_by_label("Remove the kept versions?");
    press(&mut w, "recovery.ask.keep");
    w.rest();
    assert_eq!(kept(&w), 1, "Keep leaves it");
    press_the_box(&mut w);
    press_the_box(&mut w);
    press(&mut w, "recovery.ask.remove");
    w.rest();
    assert_eq!((copies(&w), kept(&w)), (0, 0), "Remove takes it");
    assert_eq!(copies_on_disk(root.path()), 0);
}

/// The two questions are dialogs like every other: each has its help button, and F1 names it and leaves it open.
#[test]
fn the_questions_about_kept_versions_have_their_help() {
    let root = TempDir::new("keep-help");
    let mut w = one_of_each(root.path());
    press(&mut w, "recovery.discardAll");
    f1_names(&mut w, "card_kept_discard", "recovery.ask.cancel");
    press(&mut w, "recovery.later");
    w.rest();
    press_the_box(&mut w);
    f1_names(&mut w, "card_kept_remove", "recovery.ask.keep");
}

/// The question `dialog` is on view with its help button, F1 names it and it stays; `answer` closes it.
fn f1_names(w: &mut Window, dialog: &str, answer: &str) {
    assert!(w.state().element(&format!("dialog.help.{dialog}")).is_some(), "`{dialog}` has its help button");
    key(w, Key::F1, Modifiers::NONE);
    w.rest();
    assert_eq!(w.state().window_state()["help"]["context"], format!("dialog:{dialog}"));
    press(w, answer);
    w.rest();
}
