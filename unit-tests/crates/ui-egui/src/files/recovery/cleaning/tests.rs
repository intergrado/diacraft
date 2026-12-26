//! The tests of the copies that go on threads of their own. A test that says when such a thread runs keeps its job, and runs it when it wants to.

use std::cell::RefCell;
use std::path::Path;
use std::time::Duration;

use super::*;
use crate::files::recovery::RETIRE_RETRY;
use crate::files::recovery::store;
use crate::files::recovery::tests::{LONG, Other, Scratch, slots, with_a_copy};
use crate::work;
use serde_json::json;

thread_local! {
    static KEPT: RefCell<Vec<Job>> = const { RefCell::new(Vec::new()) };
}

type Job = Box<dyn FnOnce() + Send>;

/// Keeps a job in the place of the thread that would run it.
fn keep(job: Job) -> std::io::Result<()> {
    KEPT.with(|kept| kept.borrow_mut().push(job));
    Ok(())
}

/// Waits until `file` is there, for as long as a slow machine takes.
fn wait_for(file: &Path) {
    let until = Deadline::after(LONG);
    while !file.exists() {
        assert!(until.pause(), "{} never came", file.display());
    }
}

/// A save on a slow disk: the frame it ends in waits for nothing of the copy, which is no copy of the window any more. The thread then marks it before it takes anything of it away.
#[test]
fn a_save_ends_its_frame_without_waiting_for_the_disk() {
    let (root, own) = (Scratch::new("kept"), Scratch::new("kept-drawing"));
    let (mut app, ctx, clock) = with_a_copy(root.path());
    let folder = app.recovery.copy.slot_path.clone().unwrap();
    app.recovery.cleaning.starter = Some(keep);
    work::reset();
    app.execute("file.save_as", &json!({"path": own.path().join("saved.diacraft")})).unwrap();
    app.advance_recovery(&ctx);
    assert_eq!(work::work().folders_synced, 0, "the window's thread waited for the disk");
    assert!(app.recovery.copy.slot_path.is_none(), "the copy is not the drawing's any more");
    app.execute("shape.drop", &json!({"page":1,"master":"rectangle","x":4,"y":4})).unwrap();
    app.advance_recovery(&ctx);
    clock.advance(Duration::from_secs(600));
    app.advance_recovery(&ctx);
    crate::files::recovery::tests::finish(&mut app);
    assert_ne!(app.recovery.copy.slot_path.as_ref(), Some(&folder), "and is not written again");
    assert!(folder.is_dir() && store::list(root.path()).unwrap().is_empty(), "no other window is offered it while it waits");

    // The store's lock is another window's, so that the thread stops between the marker and the removal.
    let other = Other::holding(root.path(), LONG);
    let jobs = KEPT.with(RefCell::take);
    assert_eq!(jobs.len(), 1, "the marker and the removal are one job");
    let thread = std::thread::spawn(move || jobs.into_iter().for_each(|job| job()));
    wait_for(&folder.join("retired"));
    assert!(folder.join("active").is_file(), "the marker is there while the copy is whole");
    drop(other);
    thread.join().unwrap();
    assert!(!folder.exists(), "and then the copy goes");
}

/// The program ends when a copy is marked and not yet taken away: its locks end with it, and the next start offers nothing and finishes the removal.
#[test]
fn a_program_that_ends_between_the_marker_and_the_removal_leaves_no_copy_to_offer() {
    let root = Scratch::new("between");
    let (mut app, _ctx, _clock) = with_a_copy(root.path());
    let id = app.drawings.held().unwrap();
    let copies = app.let_copies_go(&id.into());
    assert_eq!(copies.len(), 1);
    for copy in &copies {
        Slot::retire(copy.folder()).unwrap();
    }
    drop(copies);
    assert_eq!(slots(root.path()).len(), 1, "the copy is still on the disk");
    assert!(store::list(root.path()).unwrap().is_empty());
    assert_eq!(slots(root.path()), Vec::<PathBuf>::new());
}

/// A window that closes while a copy waits for its thread writes the marker itself: the thread may never run.
#[test]
fn at_the_end_of_the_window_a_copy_on_its_way_is_marked() {
    let (root, own) = (Scratch::new("kept-exit"), Scratch::new("kept-exit-drawing"));
    let (mut app, _ctx, _clock) = with_a_copy(root.path());
    let folder = app.recovery.copy.slot_path.clone().unwrap();
    app.recovery.cleaning.starter = Some(keep);
    app.execute("file.save_as", &json!({"path": own.path().join("saved.diacraft")})).unwrap();
    assert!(!folder.join("retired").exists(), "its thread has not run");
    app.recovery.exit_wait = Some(Duration::ZERO);
    eframe::App::on_exit(&mut app);
    assert!(folder.join("retired").is_file());
    // The process ends, and the job it never ran goes with it.
    KEPT.with(RefCell::take);
    drop(app);
    assert!(store::list(root.path()).unwrap().is_empty(), "the next start offers nothing");
}

/// A copy that cannot be marked (here a folder stands in the marker's place) is said and tried again a while later, and is no copy of the window meanwhile.
#[test]
fn a_copy_that_cannot_be_marked_is_said_and_tried_again() {
    let (root, own) = (Scratch::new("unmarked"), Scratch::new("unmarked-drawing"));
    let (mut app, ctx, clock) = with_a_copy(root.path());
    let folder = app.recovery.copy.slot_path.clone().unwrap();
    std::fs::create_dir(folder.join("retired")).unwrap();
    app.execute("file.save_as", &json!({"path": own.path().join("saved.diacraft")})).unwrap();
    assert!(app.recovery.cleaning.wait(Deadline::after(LONG)));
    app.advance_recovery(&ctx);
    assert!(app.notice().is_some_and(|words| words.contains("Could not retire the recovery copy")), "{:?}", app.notice());
    assert!(folder.join("active").is_file(), "nothing of it was taken away");
    std::fs::remove_dir(folder.join("retired")).unwrap();
    app.advance_recovery(&ctx);
    assert!(app.recovery.cleaning.failure().is_some(), "it waits for its time");
    clock.advance(RETIRE_RETRY);
    app.advance_recovery(&ctx);
    assert!(app.recovery.cleaning.wait(Deadline::after(LONG)));
    assert!(!folder.exists());
    assert_eq!(app.recovery.cleaning.failure(), None);
}

/// A thread that cannot be started leaves the copy with the window, which tries again.
#[test]
fn a_thread_that_cannot_start_leaves_the_copy_to_be_tried_again() {
    let (root, own) = (Scratch::new("no-thread"), Scratch::new("no-thread-drawing"));
    let (mut app, ctx, clock) = with_a_copy(root.path());
    app.recovery.cleaning.starter = Some(|_| Err(std::io::Error::other("no thread")));
    app.execute("file.save_as", &json!({"path": own.path().join("saved.diacraft")})).unwrap();
    app.advance_recovery(&ctx);
    assert_eq!(slots(root.path()).len(), 1);
    assert!(store::list(root.path()).unwrap().is_empty(), "no other window is offered it");
    app.recovery.cleaning.starter = None;
    clock.advance(RETIRE_RETRY);
    app.advance_recovery(&ctx);
    assert!(app.recovery.cleaning.wait(Deadline::after(LONG)));
    assert_eq!(slots(root.path()), Vec::<PathBuf>::new());
}

/// The notice of a copy that cannot be marked is a text of the lookup.
#[test]
fn the_notice_of_a_copy_that_cannot_be_marked_is_looked_up() {
    let (root, own) = (Scratch::new("unmarked-words"), Scratch::new("unmarked-words-drawing"));
    let (mut app, ctx, _clock) = with_a_copy(root.path());
    let folder = app.recovery.copy.slot_path.clone().unwrap();
    std::fs::create_dir(folder.join("retired")).unwrap();
    diacraft_i18n::set_language(diacraft_i18n::catalogs().lang("pseudo").expect("a debug build has the pseudo language"));
    app.execute("file.save_as", &json!({"path": own.path().join("saved.diacraft")})).unwrap();
    assert!(app.recovery.cleaning.wait(Deadline::after(LONG)));
    app.advance_recovery(&ctx);
    assert!(app.notice().is_some_and(|words| words.starts_with('⟦')), "{:?}", app.notice());
}
