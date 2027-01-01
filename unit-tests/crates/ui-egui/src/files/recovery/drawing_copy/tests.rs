//! The tests of one drawing's recovery copy, over a store in a temporary folder: where a write that ends goes, what a retirement takes away and what moves
//! with the drawing.

use super::*;
use crate::app::DiacraftApp;
use crate::files::recovery::Finished;
use crate::files::recovery::store::{self, Deadline, Snapshot};
use crate::files::recovery::tests::Scratch;
use diacraft_engine::Session;
use diacraft_engine::doc::Document;
use std::sync::Arc;

/// The version of a drawing with no master window.
fn version_of(doc: &Arc<Document>) -> Version {
    Arc::downgrade(doc).into()
}

/// A copy with a checkpoint written and its slot held, as a drawing's is once a write has ended.
fn written(root: &Path, title: &str) -> DrawingCopy {
    let mut copy = DrawingCopy::default();
    let mut slot = copy.take_for_write(root).unwrap();
    let snapshot = Snapshot { title: title.to_owned(), original: None, saved: "2026-12-12T00:00:00Z".to_owned(), ..Snapshot::default() };
    slot.write(&snapshot, |path| std::fs::write(path, b"copy")).unwrap();
    copy.write_ended(slot, Version::default(), Ok(())).unwrap();
    copy
}

#[test]
fn a_write_that_ends_goes_back_to_its_own_copy() {
    let root = Scratch::new("copies");
    let (first, second) = (Arc::new(Document::new_blank()), Arc::new(Document::new_blank()));
    let mut front = DrawingCopy::default();
    let mut behind = DrawingCopy::default();
    let slot_front = front.take_for_write(root.path()).unwrap();
    let slot_behind = behind.take_for_write(root.path()).unwrap();
    let folders = (slot_front.path().to_path_buf(), slot_behind.path().to_path_buf());
    assert!(front.is_writing() && behind.is_writing());
    // The write of the drawing behind ends first.
    for (slot, version) in [(slot_behind, version_of(&second)), (slot_front, version_of(&first))] {
        let copy = DrawingCopy::for_write([&mut front, &mut behind], &slot).expect("a copy awaits the write");
        copy.write_ended(slot, version, Ok(())).unwrap();
    }
    assert_eq!(front.slot.as_ref().map(Slot::path), Some(folders.0.as_path()), "the drawing in front has its own slot");
    assert_eq!(behind.slot.as_ref().map(Slot::path), Some(folders.1.as_path()), "and the drawing behind has its own");
    assert!(front.holds(&version_of(&first)) && behind.holds(&version_of(&second)), "each holds the version it wrote");
}

#[test]
fn a_write_for_a_copy_that_was_retired_is_taken_away() {
    let root = Scratch::new("copies");
    let mut app = DiacraftApp::new(Session::isolated(), None).with_recovery(root.path().to_path_buf());
    let slot = app.recovery.copy.take_for_write(root.path()).unwrap();
    let folder = slot.path().to_path_buf();
    app.retire_recovery();
    app.recovery_finished(Finished::Write { slot, version: Version::default(), result: Ok(()) });
    assert!(app.recovery.copy.slot.is_none(), "no copy asks for the slot");
    assert!(app.recovery.cleaning.wait(Deadline::after(Duration::from_secs(60))), "the removal ends");
    assert!(!folder.exists(), "and the folder is gone");
}

/// A copy is written on a thread of its own: its drawing can go to the back meanwhile, and has the slot when it comes to the front again.
#[test]
fn a_write_that_ends_while_its_drawing_is_behind_goes_back_to_it() {
    let root = Scratch::new("copies");
    let mut app = DiacraftApp::new(Session::isolated(), None).with_recovery(root.path().to_path_buf());
    let first = app.drawings.front().unwrap();
    let slot = app.recovery.copy.take_for_write(root.path()).unwrap();
    let folder = slot.path().to_path_buf();
    app.add_drawing(Session::isolated()).unwrap();
    assert!(!app.recovery.copy.is_writing(), "the drawing in front has no copy");
    app.recovery_finished(Finished::Write { slot, version: Version::default(), result: Ok(()) });
    assert!(app.recovery.copy.slot.is_none(), "the copy is not the one's in front");
    app.switch_drawing(first).unwrap();
    assert_eq!(app.recovery.copy.slot.as_ref().map(Slot::path), Some(folder.as_path()), "it is its own drawing's");
    assert!(app.recovery.cleaning.wait(Deadline::after(Duration::from_secs(60))));
    assert!(folder.exists(), "and nothing took it away");
}

/// A drawing that is taken out of the window leaves no copy that the next start would offer, in front or behind.
#[test]
fn a_drawing_that_is_taken_out_takes_its_copy_along() {
    let root = Scratch::new("copies");
    let mut app = DiacraftApp::new(Session::isolated(), None).with_recovery(root.path().to_path_buf());
    let first = app.drawings.front().unwrap();
    app.recovery.copy = written(root.path(), "first");
    let second = app.add_drawing(Session::isolated()).unwrap();
    app.recovery.copy = written(root.path(), "second");
    let third = app.add_drawing(Session::isolated()).unwrap();
    app.recovery.copy = written(root.path(), "third");
    let folders = |app: &mut DiacraftApp, id| app.in_drawing(id, |app| app.recovery.copy.slot_path.clone().unwrap()).unwrap();
    let paths = [first, second, third].map(|id| folders(&mut app, id));
    app.remove_drawing(second).unwrap();
    app.remove_drawing(third).unwrap();
    assert!(app.recovery.cleaning.wait(Deadline::after(Duration::from_secs(60))), "the removals end");
    assert_eq!(paths.map(|path| path.exists()), [true, false, false], "only the drawing that is open has its copy");
}

#[test]
fn retiring_one_copy_leaves_the_other_on_the_disk() {
    let root = Scratch::new("copies");
    let mut front = written(root.path(), "front");
    let behind = written(root.path(), "behind");
    let (gone, kept) = (front.slot_path.clone().unwrap(), behind.slot_path.clone().unwrap());
    assert!(gone.is_dir() && kept.is_dir(), "both folders are on the disk");
    let copy = front.retire_checkpoint().expect("the copy holds its slot");
    Slot::retire(copy.folder()).unwrap();
    copy.take_away(Duration::from_secs(60)).unwrap();
    assert!(!gone.exists() && kept.is_dir(), "only the retired copy's folder is gone");
    assert!(front.slot_path.is_none() && behind.slot_path.is_some());
    // A window that ends without closing leaves the other copy for the next start.
    drop(behind);
    let listed = store::list(root.path()).unwrap();
    assert_eq!(listed.iter().filter_map(|record| record.drawing.parent()).collect::<Vec<_>>(), [kept.as_path()]);
}

#[test]
fn two_copies_swapped_keep_their_deadlines() {
    let (now, wait) = (Duration::from_secs(100), Duration::from_secs(600));
    let mut front = DrawingCopy::default();
    let mut behind = DrawingCopy::default();
    assert_eq!(front.due_in(now, wait), Some(wait), "the first look starts the wait");
    behind.due_after(now, Duration::from_secs(30));
    std::mem::swap(&mut front, &mut behind);
    let later = Duration::from_secs(120);
    assert_eq!(front.due_in(later, wait), Some(Duration::from_secs(10)), "the drawing now in front keeps its own deadline");
    assert_eq!(behind.due_in(later, wait), Some(Duration::from_secs(580)), "and so does the drawing now behind");
    assert_eq!(front.due_in(Duration::from_secs(130), wait), None, "due when its time has come");
}

#[test]
fn a_drawing_with_no_copy_retires_with_nothing_on_the_disk() {
    let root = Scratch::new("copies");
    let mut copy = DrawingCopy::default();
    assert!(copy.retire_checkpoint().is_none(), "no slot to take away");
    assert!(copy.retire_opened().is_none(), "and no opened copy");
    assert!(!copy.is_writing());
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0, "nothing was made");
}

/// A drawing that goes to the back has its changes written at once, and nothing when the store holds them: a new interval does not put the write off.
#[test]
fn a_drawing_that_goes_to_the_back_is_due_at_once() {
    let (now, wait) = (Duration::from_secs(100), Duration::from_secs(600));
    let (kept, changed) = (Arc::new(Document::new_blank()), Arc::new(Document::new_blank()));
    let mut copy = DrawingCopy { saved_version: version_of(&kept), ..DrawingCopy::default() };
    copy.due_after(now, wait);
    copy.drawing_was_hidden(&version_of(&kept));
    assert_eq!(copy.due_in(now, wait), Some(wait), "the store holds what it has");
    copy.drawing_was_hidden(&version_of(&changed));
    copy.restart_wait();
    assert_eq!(copy.due_in(now, wait), None, "its changes are due");
}

#[test]
fn a_failure_is_new_until_a_write_works() {
    let root = Scratch::new("copies");
    let mut copy = DrawingCopy::default();
    assert!(copy.is_new_failure("no room"));
    assert!(!copy.is_new_failure("no room"), "it is said once");
    assert!(copy.is_new_failure("no disk"), "another reason is said");
    let slot = copy.take_for_write(root.path()).unwrap();
    copy.write_ended(slot, Version::default(), Ok(())).unwrap();
    assert!(copy.is_new_failure("no disk"), "and so is the same one once a write has worked");
}
