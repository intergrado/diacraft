//! A save into a folder that the system does not confirm is on the disk (some network drives and mounted file systems never do): the file is in place, the status bar says
//! once for each folder that DiaCraft keeps a recovery copy, and the copy stays until a later save is safe, the drawing is closed or the program ends in the ordinary way.
//! The Save dialog is a picker that answers the path the test holds; the recovery store is a folder of the test.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use diacraft_engine::test_support::disk_write::{confirm, leave_unconfirmed};
use diacraft_ui_egui::prefs_host::{LocaleSource, Profile, WindowPrefs};
use diacraft_ui_egui::{DiacraftApp, SavePicker, start_session};
use egui::Key;
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::text::editing::key;
use crate::files::recovery_start::copies_on_disk;
use crate::files::saving::{ctrl, ctrl_shift};
use crate::support::{Rest, TempDir, Window, press, run_command, window};

/// What the status bar adds to "Saved <name>." where DiaCraft keeps a copy.
const KEPT: &str = "This folder does not confirm that the file is on the disk, so DiaCraft keeps a recovery copy.";
/// The row's line of a copy of a drawing saved so.
const ROW: &str = "Saved, but not confirmed on the disk";

/// The file the Save dialog answers, which a test changes between saves.
type Answer = Arc<Mutex<PathBuf>>;

/// A window on a new blank drawing with its recovery store in `store` and a Save dialog that answers `answer`.
fn start(store: &Path, answer: &Answer) -> Window {
    let prefs = Profile::<WindowPrefs>::in_memory(LocaleSource::Fixed(None));
    let picked = Arc::clone(answer);
    let picker: SavePicker = Arc::new(move |_| Some(picked.lock().unwrap().clone()));
    let app = DiacraftApp::new(start_session(), None).with_prefs(prefs).with_save_picker(picker).with_recovery(store.to_path_buf());
    let mut w = window(app, [900.0, 600.0]);
    w.rest();
    w
}

fn answer_with(file: PathBuf) -> Answer {
    Arc::new(Mutex::new(file))
}

fn drop_a_shape(w: &mut Window) {
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}));
}

/// How many copies the window's list holds, and whether its card is open.
fn listed(w: &Window) -> (u64, bool) {
    let recovery = &w.state().window_state()["recovery"];
    (recovery["copies"].as_u64().unwrap(), recovery["card"].as_bool().unwrap())
}

#[test]
fn the_status_bar_says_it_once_for_each_folder() {
    let (store, first, second) = (TempDir::new("unconfirmed-store"), TempDir::new("unconfirmed-first"), TempDir::new("unconfirmed-second"));
    leave_unconfirmed(first.path());
    leave_unconfirmed(second.path());
    let answer = answer_with(first.file("plan.diacraft"));
    let mut w = start(store.path(), &answer);
    drop_a_shape(&mut w);
    key(&mut w, Key::S, ctrl_shift());
    assert_eq!(w.state().notice(), Some(format!("Saved plan.diacraft. {KEPT}").as_str()));
    drop_a_shape(&mut w);
    key(&mut w, Key::S, ctrl());
    assert_eq!(w.state().notice(), Some("Saved plan.diacraft."), "the folder is told of once");
    *answer.lock().unwrap() = second.file("copy.diacraft");
    key(&mut w, Key::S, ctrl_shift());
    assert_eq!(w.state().notice(), Some(format!("Saved copy.diacraft. {KEPT}").as_str()), "another folder says it again");
    *answer.lock().unwrap() = first.file("third.diacraft");
    key(&mut w, Key::S, ctrl_shift());
    assert_eq!(w.state().notice(), Some("Saved third.diacraft."), "and the first one not again");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_copy_is_written_at_once_and_stays_until_a_save_that_is_safe() {
    let (store, own) = (TempDir::new("unconfirmed-keep-store"), TempDir::new("unconfirmed-keep"));
    leave_unconfirmed(own.path());
    let answer = answer_with(own.file("plan.diacraft"));
    let mut w = start(store.path(), &answer);
    drop_a_shape(&mut w);
    assert_eq!(copies_on_disk(store.path()), 0, "no interval has passed");
    key(&mut w, Key::S, ctrl_shift());
    assert!(!w.state().is_dirty(), "the file holds the drawing");
    assert_eq!(copies_on_disk(store.path()), 1, "a copy is written at once, though the drawing is clean");
    w.advance(Duration::from_secs(1_200));
    w.rest();
    assert_eq!(copies_on_disk(store.path()), 1, "and stays while nothing else is saved");
    confirm(own.path());
    drop_a_shape(&mut w);
    key(&mut w, Key::S, ctrl());
    drop(w);
    let again = start(store.path(), &answer);
    assert_eq!(listed(&again), (0, false), "a save that is safe took the copy away");
}

#[test]
fn after_a_loss_of_power_the_copy_is_offered_and_its_row_says_why() {
    let (store, own) = (TempDir::new("unconfirmed-power-store"), TempDir::new("unconfirmed-power"));
    leave_unconfirmed(own.path());
    let answer = answer_with(own.file("plan.diacraft"));
    let mut w = start(store.path(), &answer);
    drop_a_shape(&mut w);
    key(&mut w, Key::S, ctrl_shift());
    // No end: the window is gone as it is when the power fails.
    drop(w);
    let mut again = start(store.path(), &answer);
    assert_eq!(listed(&again), (1, true), "the copy is offered like any other");
    assert!(again.query_by_label(ROW).is_some(), "its row says that the save was not confirmed");
    press(&mut again, "recovery.open.0");
    again.rest();
    assert_eq!(again.state().session().document().unwrap().first_foreground_page().unwrap().shapes.len(), 1, "it holds what was saved");
}

#[test]
fn a_copy_the_interval_wrote_before_the_save_is_written_again_to_say_so() {
    let (store, own) = (TempDir::new("unconfirmed-before-store"), TempDir::new("unconfirmed-before"));
    leave_unconfirmed(own.path());
    let answer = answer_with(own.file("plan.diacraft"));
    let mut w = start(store.path(), &answer);
    drop_a_shape(&mut w);
    w.advance(Duration::from_secs(600));
    w.rest();
    assert_eq!(copies_on_disk(store.path()), 1, "the interval wrote a copy of the unsaved drawing");
    key(&mut w, Key::S, ctrl_shift());
    drop(w);
    let again = start(store.path(), &answer);
    assert_eq!(listed(&again), (1, true));
    assert!(again.query_by_label(ROW).is_some());
}

#[test]
fn an_ordinary_end_takes_the_copy_away() {
    let (store, own) = (TempDir::new("unconfirmed-end-store"), TempDir::new("unconfirmed-end"));
    leave_unconfirmed(own.path());
    let answer = answer_with(own.file("plan.diacraft"));
    let mut w = start(store.path(), &answer);
    drop_a_shape(&mut w);
    key(&mut w, Key::S, ctrl_shift());
    assert_eq!(copies_on_disk(store.path()), 1);
    eframe::App::on_exit(w.state_mut());
    assert_eq!(copies_on_disk(store.path()), 0, "a drive that never confirms does not have each start offer a copy");
}

#[test]
fn closing_the_drawing_takes_the_copy_away() {
    let (store, own) = (TempDir::new("unconfirmed-closed-store"), TempDir::new("unconfirmed-closed"));
    leave_unconfirmed(own.path());
    let answer = answer_with(own.file("plan.diacraft"));
    let mut w = start(store.path(), &answer);
    drop_a_shape(&mut w);
    key(&mut w, Key::S, ctrl_shift());
    assert_eq!(copies_on_disk(store.path()), 1);
    run_command(&mut w, "file.new", json!({}));
    drop(w);
    let again = start(store.path(), &answer);
    assert_eq!(listed(&again), (0, false), "the drawing was closed");
}

#[test]
fn a_program_s_save_keeps_the_copy_too() {
    let (store, own) = (TempDir::new("unconfirmed-program-store"), TempDir::new("unconfirmed-program"));
    leave_unconfirmed(own.path());
    let mut w = start(store.path(), &answer_with(own.file("unused.diacraft")));
    drop_a_shape(&mut w);
    run_command(&mut w, "file.save_as", json!({"path": own.file("plan.diacraft")}));
    assert_eq!(copies_on_disk(store.path()), 1);
}

#[test]
fn with_recovery_off_the_sentence_ends_at_the_disk_and_no_copy_is_kept() {
    let (store, own) = (TempDir::new("unconfirmed-off-store"), TempDir::new("unconfirmed-off"));
    leave_unconfirmed(own.path());
    let answer = answer_with(own.file("plan.diacraft"));
    let mut w = start(store.path(), &answer);
    run_command(&mut w, "window.recoveryInterval", json!({"minutes": 0}));
    drop_a_shape(&mut w);
    key(&mut w, Key::S, ctrl_shift());
    assert_eq!(w.state().notice(), Some("Saved plan.diacraft. This folder does not confirm that the file is on the disk."));
    w.advance(Duration::from_secs(7_200));
    w.rest();
    assert_eq!(copies_on_disk(store.path()), 0);
}

/// Saves the drawing of the window in three calls, the file made and written on another thread, where the folder `unconfirmed` does not confirm it. → the answer.
fn save_beside(w: &mut Window, command: &str, params: &Value, unconfirmed: Option<&Path>) -> Value {
    let job = w.state_mut().begin_save(command, params).unwrap();
    let made = std::thread::scope(|scope| {
        let written = scope.spawn(|| {
            if let Some(folder) = unconfirmed {
                leave_unconfirmed(folder);
            }
            let mut made = job.make().unwrap();
            made.write().unwrap();
            made
        });
        written.join().unwrap()
    });
    let ctx = w.ctx.clone();
    let answer = w.state_mut().finish_save(&ctx, made).unwrap();
    w.rest();
    answer
}

#[test]
fn a_save_made_on_another_thread_is_told_and_keeps_the_copy_as_the_command_s_is() {
    let (store, own) = (TempDir::new("unconfirmed-beside-store"), TempDir::new("unconfirmed-beside"));
    let mut w = start(store.path(), &answer_with(own.file("unused.diacraft")));
    drop_a_shape(&mut w);
    let answer = save_beside(&mut w, "file.save_as", &json!({"path": own.file("plan.diacraft")}), Some(own.path()));
    assert_eq!(answer["flushed"], false);
    assert_eq!(w.state().notice(), Some(format!("Saved plan.diacraft. {KEPT}").as_str()));
    assert!(!w.state().is_dirty(), "the file holds the drawing");
    assert_eq!(copies_on_disk(store.path()), 1, "a copy is written at once, though the drawing is clean");
    drop_a_shape(&mut w);
    save_beside(&mut w, "file.save", &json!({}), Some(own.path()));
    assert_eq!(w.state().notice(), Some("Saved plan.diacraft."), "the folder is told of once");
    assert_eq!(copies_on_disk(store.path()), 1);
    // A save that is safe takes the copy away.
    drop_a_shape(&mut w);
    let answer = save_beside(&mut w, "file.save", &json!({}), None);
    assert!(answer.get("flushed").is_none(), "{answer}");
    drop(w);
    let again = start(store.path(), &answer_with(own.file("unused.diacraft")));
    assert_eq!(listed(&again), (0, false));
}

#[test]
fn a_save_whose_drawing_was_replaced_says_nothing_of_the_one_on_view() {
    let (store, own) = (TempDir::new("unconfirmed-gone-store"), TempDir::new("unconfirmed-gone"));
    let mut w = start(store.path(), &answer_with(own.file("unused.diacraft")));
    drop_a_shape(&mut w);
    let mut made = w.state_mut().begin_save("file.save_as", &json!({"path": own.file("plan.diacraft")})).unwrap().make().unwrap();
    leave_unconfirmed(own.path());
    made.write().unwrap();
    run_command(&mut w, "file.new", json!({}));
    w.rest();
    let kept = |w: &Window| (copies_on_disk(store.path()), w.state().window_state()["recovery"]["kept"].as_u64());
    assert_eq!(kept(&w), (1, Some(1)), "the last version of the drawing that was replaced");
    drop_a_shape(&mut w);
    let ctx = w.ctx.clone();
    assert_eq!(w.state_mut().finish_save(&ctx, made).unwrap()["drawing_gone"], true);
    w.rest();
    assert!(w.state().notice().unwrap().contains("closed or replaced while it was being saved"), "{:?}", w.state().notice());
    assert!(w.state().is_dirty() && w.state().session().path().is_none(), "the drawing on view is as unsaved as it was");
    assert_eq!(kept(&w), (1, Some(1)), "and no copy is made for it");
}
