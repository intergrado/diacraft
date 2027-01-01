//! The tests of the copies when the window ends with several drawings open. No test measures time: `exit_wait` says how long the window waits, and a hang ends a wait of the tests' own.

use std::path::PathBuf;
use std::sync::mpsc;
use std::thread::JoinHandle;

use super::*;
use crate::files::recovery::store;
use crate::files::recovery::tests::{LONG, Other, Scratch, change_a_stencil, leftovers, slots, with_a_copy, with_copies, write_all};
use crate::work;
use diacraft_testkit::fixtures::blank_session;
use serde_json::json;

/// The most drawings that are open at once.
const DRAWINGS: usize = 20;

fn marked(root: &Path) -> usize {
    slots(root).iter().filter(|slot| slot.join("retired").is_file()).count()
}

/// Undoes the one change of every drawing: each is as it was saved, and its copy is still there.
fn undo_everywhere(app: &mut DiacraftApp) {
    for id in app.drawings.row().to_vec() {
        app.in_drawing(id, |app| app.execute("edit.undo", &json!({}))).unwrap().unwrap();
    }
}

/// Another window that holds the store's lock until every copy under `root` is marked, or for as long as `LONG`. → whether it saw them all marked.
fn holding_until_all_are_marked(root: &Path, count: usize) -> JoinHandle<bool> {
    let (held, is_held) = mpsc::channel();
    let root = root.to_path_buf();
    let thread = std::thread::spawn(move || {
        let lock = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(root.join("recovery.lock")).unwrap();
        lock.lock().unwrap();
        held.send(()).unwrap();
        let until = Deadline::after(LONG / 4);
        while marked(&root) < count {
            if !until.pause() {
                return false;
            }
        }
        true
    });
    is_held.recv_timeout(LONG).unwrap();
    thread
}

/// The store's lock is another window's for longer than the window may wait: it ends all the same, waits for the disk no more once its time is out, and leaves every copy marked. The next
/// start offers none and takes them all away.
#[test]
fn the_exit_keeps_its_limit_with_twenty_drawings() {
    let root = Scratch::new("exit-twenty");
    let (mut app, _ctx, _clock) = with_copies(root.path(), DRAWINGS);
    undo_everywhere(&mut app);
    let other = Other::holding(root.path(), LONG);
    app.recovery.exit_wait = Some(Duration::ZERO);
    work::reset();
    eframe::App::on_exit(&mut app);
    assert_eq!(marked(root.path()), DRAWINGS, "every copy is marked");
    assert_eq!(work::work().folders_synced, 0, "with no time left the disk is not waited for");
    drop(app);
    drop(other);
    assert!(store::list(root.path()).unwrap().is_empty(), "the next start offers nothing");
    assert_eq!(leftovers(root.path()), Vec::<PathBuf>::new(), "and takes them away");
}

/// With time to spare every copy is marked, and the disk waited for, before the first is taken away: a process that is cut short in the middle leaves none to offer.
#[test]
fn every_copy_is_marked_before_the_first_is_taken_away() {
    let root = Scratch::new("exit-markers");
    let (mut app, _ctx, _clock) = with_copies(root.path(), DRAWINGS);
    undo_everywhere(&mut app);
    let other = holding_until_all_are_marked(root.path(), DRAWINGS);
    app.recovery.exit_wait = Some(LONG);
    work::reset();
    eframe::App::on_exit(&mut app);
    assert!(other.join().unwrap(), "the first copy was to be taken away before the last was marked");
    assert_eq!(work::work().folders_synced, DRAWINGS, "each marker is on the disk");
    assert_eq!(leftovers(root.path()), Vec::<PathBuf>::new());
}

/// Each drawing has the rule of its own: the answer about the one in front says nothing of one behind that nobody was asked about. The box that keeps the last version is
/// clear, so that a drawing let go leaves no folder.
#[test]
fn a_drawing_behind_that_nobody_was_asked_about_keeps_its_copy() {
    let root = Scratch::new("exit-unasked");
    let (mut app, _ctx, _clock) = with_copies(root.path(), 3);
    app.execute("window.keepLastVersion", &json!({"on": false})).unwrap();
    let row = app.drawings.row().to_vec();
    let folders: Vec<PathBuf> = row.iter().map(|id| app.session_and_copy(*id).unwrap().1.slot_path.clone().unwrap()).collect();
    // As the question's Don't Save does: to the second drawing, and to the one in front, which lets the window close.
    app.in_drawing(row[1], DiacraftApp::note_dont_save).unwrap();
    app.saving.may_close = true;
    eframe::App::on_exit(&mut app);
    assert_eq!(folders.iter().map(|folder| folder.exists()).collect::<Vec<_>>(), [true, false, false]);
    drop(app);
    assert_eq!(store::list(root.path()).unwrap().len(), 1, "the next start offers it");
}

/// A stencil of a drawing behind is answered for by itself: the one the person said Don't Save to goes with the window, and the one nobody was asked about is offered.
#[test]
fn a_stencil_behind_that_nobody_was_asked_about_keeps_its_copy() {
    let root = Scratch::new("exit-stencils");
    let (mut app, ctx, _clock) = with_copies(root.path(), 3);
    undo_everywhere(&mut app);
    // The copies of the drawings go first, on threads of their own: no folder is made for a stencil's copy while one of them holds the store's lock, and the clock of the test does not move on to
    // the next try.
    app.advance_recovery(&ctx);
    assert!(app.recovery.cleaning.wait(Deadline::after(LONG)), "the copies of the drawings are gone");
    let row = app.drawings.row().to_vec();
    let stencils: Vec<String> = row[..2].iter().map(|id| app.in_drawing(*id, change_a_stencil).unwrap()).collect();
    write_all(&mut app, &ctx);
    app.in_drawing(row[1], |app| app.note_dont_save_to(&stencils[1])).unwrap();
    app.saving.may_close = true;
    eframe::App::on_exit(&mut app);
    drop(app);
    let left = store::list(root.path()).unwrap();
    assert_eq!(left.iter().map(|record| record.info.as_ref().unwrap().kind).collect::<Vec<_>>(), [store::CopyKind::Stencil]);
}

/// Don't Save to a question that was called off lets no window close: the copy stays, whatever was answered.
#[test]
fn an_answer_to_a_close_that_was_called_off_takes_no_copy_away() {
    let root = Scratch::new("exit-called-off");
    let (mut app, _ctx, _clock) = with_copies(root.path(), 2);
    let row = app.drawings.row().to_vec();
    app.in_drawing(row[0], DiacraftApp::note_dont_save).unwrap();
    eframe::App::on_exit(&mut app);
    drop(app);
    assert_eq!(store::list(root.path()).unwrap().len(), 2);
}

/// The write under way is of a drawing whose copy stays: it is not taken away when it ends, and the window does not wait for it.
#[test]
fn a_write_of_a_copy_that_stays_is_left_to_its_drawing() {
    let root = Scratch::new("exit-writing");
    let (mut app, _ctx, _clock) = with_a_copy(root.path());
    let first = app.drawings.held().unwrap();
    app.add_drawing(blank_session()).unwrap();
    let (_, copy) = app.session_and_copy(first).unwrap();
    let (slot, version) = (copy.slot.take().unwrap(), copy.saved_version.clone());
    let folder = slot.path().to_path_buf();
    let (send, receive) = mpsc::channel();
    app.recovery.worker = Some(receive);
    send.send(Finished::Write { slot, version, result: Ok(()) }).unwrap();
    app.saving.may_close = true;
    eframe::App::on_exit(&mut app);
    assert!(folder.join("active").is_file() && !folder.join("retired").exists());
    drop(app);
    assert_eq!(store::list(root.path()).unwrap().len(), 1, "the next start offers it");
}

/// The window lets the files of other starts go before it waits for its copies: a file double-clicked then opens in a new start at once.
#[test]
fn the_files_of_other_starts_are_let_go_before_the_copies_are_waited_for() {
    let root = Scratch::new("exit-files-first");
    let (mut app, ctx, _clock) = with_copies(root.path(), 1);
    undo_everywhere(&mut app);
    let opens = crate::DocumentOpens::default();
    app = app.with_document_opens(opens.clone(), &ctx);
    let (tell, told) = mpsc::channel();
    let folder = root.path().to_path_buf();
    opens.at_the_end(move |_| tell.send((slots(&folder).len(), marked(&folder))).unwrap());
    eframe::App::on_exit(&mut app);
    assert_eq!(told.try_recv(), Ok((1, 0)), "the copy was there and not marked yet");
    assert_eq!(leftovers(root.path()), Vec::<PathBuf>::new());
    assert!(!opens.hand_over(crate::HandedOver::default(), LONG), "nothing is taken from then on");
}
