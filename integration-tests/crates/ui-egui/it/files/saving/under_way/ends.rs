//! What waits for the end of a save, and what a save that was refused leaves: a close, a New and an Open, the question about unsaved changes, and the end of the window with its recovery copies.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use diacraft_ui_egui::prefs_host::{LocaleSource, Profile, WindowPrefs};
use diacraft_ui_egui::{DiacraftApp, DocumentOpens};
use egui::{Key, ViewportCommand};

use super::{CARD, Held, shapes_in, steps};
use crate::drawings::opening::titles;
use crate::edit::text::editing::{key_without_waiting, shape_ids};
use crate::files::closing::during_export::ask_to_close;
use crate::files::recovery_start::copies_on_disk;
use crate::files::saving::ctrl;
use crate::support::{Rest, TempDir, press};
use egui_kittest::kittest::Queryable;

const WAITS: &str = "Waiting for plan.diacraft to be written before closing...";

/// The interval of the recovery copies, in minutes.
const INTERVAL: u64 = 10;

fn is_held_back(sent: &[ViewportCommand]) -> bool {
    sent.contains(&ViewportCommand::CancelClose) && !sent.contains(&ViewportCommand::Close)
}

/// A window with its recovery store in `root`.
fn with_store(app: DiacraftApp, root: &Path) -> DiacraftApp {
    app.with_prefs(Profile::<WindowPrefs>::in_memory(LocaleSource::Fixed(None))).with_recovery(root.to_path_buf())
}

#[test]
fn close_during_a_save_waits_for_it() {
    let mut held = Held::new("save-close");
    held.save();
    for _ in 0..2 {
        let sent = ask_to_close(&mut held.w);
        assert!(is_held_back(&sent), "{sent:?}");
        steps(&mut held.w, 2);
        assert_eq!(held.w.state().notice(), Some(WAITS));
        assert!(!held.w.state().prompt_open() && held.w.query_by_label("Wait").is_none(), "nothing is asked, the second time either");
    }
    let sent = held.let_go();
    assert!(sent.contains(&ViewportCommand::Close), "the window closes by itself: {sent:?}");
    assert_eq!(shapes_in(&held.file), 2, "with the file written");
}

/// The answer Save to the question of the window's close: the close is done when the save has ended, and asked for once more meanwhile it still waits.
#[test]
fn the_save_of_a_close_is_waited_for() {
    let mut held = Held::new("save-close-question");
    ask_to_close(&mut held.w);
    steps(&mut held.w, 2);
    assert!(held.w.state().prompt_open());
    press(&mut held.w, "prompt.save");
    assert!(held.w.state().saving_now());
    let sent = ask_to_close(&mut held.w);
    assert!(is_held_back(&sent), "{sent:?}");
    let sent = held.let_go();
    assert!(sent.contains(&ViewportCommand::Close), "{sent:?}");
    assert_eq!(shapes_in(&held.file), 2);
}

#[test]
fn a_failed_save_keeps_the_window_and_the_drawing() {
    let mut held = Held::new("save-failed");
    held.save();
    ask_to_close(&mut held.w);
    std::fs::remove_dir_all(held.dir.file("in")).unwrap();
    let sent = held.let_go();
    assert!(!sent.contains(&ViewportCommand::Close), "{sent:?}");
    let told = held.w.state().open_error().unwrap().to_owned();
    assert!(told.starts_with("plan.diacraft was not saved.") && told.contains("The drawing is as it was"), "{told}");
    steps(&mut held.w, 5);
    assert!(!held.w.state().prompt_open(), "the close is called off");
    assert!(held.w.state().is_dirty() && held.w.query_by_label(CARD).is_none());
    assert_eq!(shape_ids(&held.w).len(), 2);
    // The next one works.
    std::fs::create_dir(held.dir.file("in")).unwrap();
    held.save();
    held.let_go();
    assert_eq!((held.w.state().is_dirty(), held.w.state().open_error()), (false, None));
    assert_eq!(shapes_in(&held.file), 2);
}

/// A program's `app.quit` is asked nothing: it waits for the save, and is called off when the file could not be written.
#[test]
fn a_programs_quit_waits_for_the_save() {
    for is_written in [true, false] {
        let mut held = Held::new("save-quit");
        held.save();
        crate::support::call(&mut held.w, &held.tx, "app.quit", serde_json::json!({})).unwrap();
        held.w.advance(Duration::from_secs(1));
        steps(&mut held.w, 2);
        let sent = ask_to_close(&mut held.w);
        assert!(is_held_back(&sent), "{sent:?}");
        if !is_written {
            std::fs::remove_dir_all(held.dir.file("in")).unwrap();
        }
        let sent = held.let_go();
        assert_eq!(sent.contains(&ViewportCommand::Close), is_written, "{sent:?}");
        assert_eq!(held.w.state().open_error().is_some(), !is_written);
        assert_eq!(held.w.state().quit_requested(), is_written, "another quit can be asked for");
    }
}

#[test]
fn a_file_changed_on_the_disk_while_the_save_ran_is_asked_about() {
    let mut held = Held::new("save-changed");
    held.save();
    std::fs::write(&held.file, b"something else").unwrap();
    held.let_go();
    assert!(held.w.state().changed_prompt_open(), "{:?}", held.w.state().open_error());
    assert_eq!(std::fs::read(&held.file).unwrap(), b"something else", "nothing is written yet");
    press(&mut held.w, "changed.overwrite");
    held.let_go();
    assert!(!held.w.state().changed_prompt_open() && !held.w.state().is_dirty());
    assert_eq!(shapes_in(&held.file), 2);
}

/// The close that waited for the save waits for the answer too: Overwrite saves and closes, and Cancel does neither.
#[test]
fn a_close_waits_for_the_answer_about_the_file() {
    for answer in ["changed.overwrite", "changed.cancel"] {
        let mut held = Held::new("save-changed-close");
        held.save();
        ask_to_close(&mut held.w);
        std::fs::write(&held.file, b"something else").unwrap();
        let sent = held.let_go();
        assert!(held.w.state().changed_prompt_open() && !sent.contains(&ViewportCommand::Close), "{sent:?}");
        press(&mut held.w, answer);
        let mut sent = crate::support::commands(&held.w);
        sent.extend(held.let_go());
        let overwrites = answer == "changed.overwrite";
        assert_eq!((sent.contains(&ViewportCommand::Close), held.w.state().is_dirty()), (overwrites, !overwrites), "{answer}: {sent:?}");
        assert!(!held.w.state().prompt_open(), "{answer}: nothing more is asked");
    }
}

#[test]
fn save_then_open_goes_on_when_the_save_ended() {
    let opens = DocumentOpens::default();
    let mut held = Held::with("save-open", |app| app.with_document_opens(opens.clone(), &egui::Context::default()));
    let other = held.dir.file("other.diacraft");
    std::fs::copy(&held.file, &other).unwrap();
    held.save();
    opens.push(&other);
    steps(&mut held.w, 10);
    assert!(held.w.state().opening_now().is_none(), "the file waits");
    assert_eq!(titles(&held.w), ["plan.diacraft"]);
    held.let_go();
    held.w.rest();
    assert_eq!(titles(&held.w), ["plan.diacraft", "other.diacraft"], "and has a tab of its own then");
    assert_eq!(shapes_in(&held.file), 2);
}

/// Ctrl+N during a save makes its drawing when the save has ended, and none when the save was refused.
#[test]
fn a_new_drawing_waits_for_the_save() {
    for is_written in [true, false] {
        let mut held = Held::new("save-new");
        held.save();
        key_without_waiting(&mut held.w, Key::N, ctrl());
        steps(&mut held.w, 3);
        assert_eq!(titles(&held.w).len(), 1);
        if !is_written {
            std::fs::remove_dir_all(held.dir.file("in")).unwrap();
        }
        held.let_go();
        assert_eq!(titles(&held.w).len(), if is_written { 2 } else { 1 });
    }
}

/// No recovery copy is written while a save runs, whatever time passes, and the end of the save leaves none.
#[test]
fn no_recovery_copy_is_written_during_a_save() {
    let root = TempDir::new("save-recovery");
    let mut held = Held::with("save-recovery-file", |app| with_store(app, root.path()));
    held.save();
    held.w.advance(Duration::from_secs(INTERVAL * 60));
    steps(&mut held.w, 10);
    assert!(!held.w.state().recovery_working());
    assert_eq!(copies_on_disk(root.path()), 0);
    held.let_go();
    held.w.rest();
    assert_eq!(copies_on_disk(root.path()), 0);
    assert_eq!(shapes_in(&held.file), 2);
}

/// A window that ends waits for its save, and takes the recovery copy away once the file is whole.
#[test]
fn a_window_that_ends_waits_for_its_save() {
    let root = TempDir::new("save-exit");
    let mut held = Held::with("save-exit-file", |app| with_store(app, root.path()));
    held.w.advance(Duration::from_secs(INTERVAL * 60));
    held.w.rest();
    assert_eq!(copies_on_disk(root.path()), 1);
    held.save();
    let gate = Arc::clone(&held.hold);
    let opener = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(30));
        gate.open();
    });
    eframe::App::on_exit(held.w.state_mut());
    opener.join().unwrap();
    assert_eq!(shapes_in(&held.file), 2, "the file was written before the window went");
    assert_eq!(copies_on_disk(root.path()), 0);
}

/// A save that does not end within the limit leaves the recovery copy, which the next start offers.
#[test]
fn a_save_that_does_not_end_leaves_the_recovery_copy() {
    let root = TempDir::new("save-exit-late");
    let mut held = Held::with("save-exit-late-file", |app| with_store(app, root.path()).with_save_exit_wait(Duration::ZERO));
    held.w.advance(Duration::from_secs(INTERVAL * 60));
    held.w.rest();
    held.save();
    eframe::App::on_exit(held.w.state_mut());
    assert_eq!(copies_on_disk(root.path()), 1);
    assert_eq!(shapes_in(&held.file), 1, "the file is the old one, whole");
    held.hold.open();
}
