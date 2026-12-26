//! The room and the age of kept versions: what goes first when the store is full, and what a sweep takes away.

use std::io::Write as _;

use jiff::{SignedDuration, Timestamp};

use super::*;
use crate::files::recovery::store::closed_mark;

fn at(words: &str) -> Timestamp {
    words.parse().unwrap()
}

/// A copy written as `title`, closed without saving at `closed`, by a slot that then ends.
fn kept_copy(root: &Path, title: &str, closed: Timestamp) -> PathBuf {
    let mut slot = Slot::create(root).unwrap();
    closed_mark::write(slot.path(), closed).unwrap();
    let snapshot = Snapshot { title: title.to_owned(), original: None, saved: closed.to_string(), ..Snapshot::default() };
    slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"kept")).unwrap();
    slot.path().to_path_buf()
}

fn full_of_crash_copies(root: &Path, count: usize) {
    for n in 0..count {
        stale_copy(root, &format!("crash {n}"), u32::try_from(n).unwrap(), 4);
    }
}

#[test]
fn a_kept_version_goes_before_a_copy_of_a_crash() {
    let temp = Scratch::new("kept-room");
    let root = temp.path();
    full_of_crash_copies(root, MAX_SLOTS - 1);
    kept_copy(root, "kept", at("2027-01-01T00:00:00Z"));
    stale_copy(root, "new", 59, 4);
    let kept = titles(root);
    assert!(kept.contains(&"new".to_owned()) && !kept.contains(&"kept".to_owned()), "{kept:?}");
    assert_eq!(kept.len(), MAX_SLOTS, "every copy of a crash is there");
}

#[test]
fn the_oldest_kept_version_goes_first() {
    let temp = Scratch::new("kept-oldest");
    let root = temp.path();
    full_of_crash_copies(root, MAX_SLOTS - 2);
    kept_copy(root, "older", at("2026-12-12T01:00:00Z"));
    kept_copy(root, "newer", at("2026-12-12T02:00:00Z"));
    stale_copy(root, "new", 59, 4);
    let kept = titles(root);
    assert!(kept.contains(&"newer".to_owned()) && !kept.contains(&"older".to_owned()), "{kept:?}");
}

#[test]
fn a_kept_version_takes_no_copy_of_a_crash_away() {
    let temp = Scratch::new("kept-no-room");
    let root = temp.path();
    full_of_crash_copies(root, MAX_SLOTS);
    let mut slot = Slot::create(root).unwrap();
    closed_mark::write(slot.path(), at("2026-12-12T03:00:00Z")).unwrap();
    let snapshot = Snapshot { title: "kept".to_owned(), original: None, saved: "2026-12-12T03:00:00Z".to_owned(), ..Snapshot::default() };
    let refused = slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"kept"));
    assert!(refused.is_err_and(|why| NoRoom::caused(&why)));
    drop(slot);
    assert_eq!(titles(root).len(), MAX_SLOTS);
}

/// Kept versions come after the copies of a crash in the list, the newest first.
#[test]
fn the_list_holds_the_copies_of_a_crash_first() {
    let temp = Scratch::new("kept-order");
    let root = temp.path();
    kept_copy(root, "older kept", at("2026-12-12T01:00:00Z"));
    stale_copy(root, "crash", 1, 4);
    kept_copy(root, "newer kept", at("2026-12-12T02:00:00Z"));
    assert_eq!(titles(root), ["crash", "newer kept", "older kept"]);
}

#[test]
fn the_eleventh_and_the_eighth_day() {
    let temp = Scratch::new("kept-sweep");
    let root = temp.path();
    let now = at("2026-12-20T12:00:00Z");
    for hours in 1..=11 {
        kept_copy(root, &hours.to_string(), now - SignedDuration::from_hours(hours));
    }
    sweep_kept(root, now, None).unwrap();
    let left = titles(root);
    assert_eq!(left.len(), MOST_KEPT, "{left:?}");
    assert!(!left.contains(&"11".to_owned()), "the oldest of eleven goes: {left:?}");
    let week = SignedDuration::from_hours(7 * 24);
    let second = SignedDuration::from_secs(1);
    let crash = Scratch::new("kept-sweep-age");
    kept_copy(crash.path(), "under", now - week + second);
    kept_copy(crash.path(), "over", now - week - second);
    stale_copy(crash.path(), "a crash of long ago", 1, 4);
    sweep_kept(crash.path(), now, None).unwrap();
    assert_eq!(titles(crash.path()), ["a crash of long ago", "under"], "the eighth day goes, and a copy of a crash has no age");
}

#[test]
fn a_clock_that_went_back_throws_nothing_away() {
    let temp = Scratch::new("kept-clock");
    let root = temp.path();
    let now = at("2026-12-01T00:00:00Z");
    for n in 0..3 {
        kept_copy(root, &n.to_string(), at("2027-03-01T00:00:00Z") + SignedDuration::from_hours(n));
    }
    sweep_kept(root, now, None).unwrap();
    assert_eq!(titles(root).len(), 3);
    for n in 3..MOST_KEPT {
        kept_copy(root, &n.to_string(), at("2027-03-02T00:00:00Z"));
    }
    let added = kept_copy(root, "added", now);
    sweep_kept(root, now, Some(&added)).unwrap();
    let left = titles(root);
    assert_eq!(left.len(), MOST_KEPT, "{left:?}");
    assert!(left.contains(&"added".to_owned()), "the one just written stays, however old it looks: {left:?}");
}

#[test]
fn discarding_a_kept_version_takes_its_mark_and_folder() {
    let temp = Scratch::new("kept-discard");
    let root = temp.path();
    let folder = kept_copy(root, "kept", at("2026-12-12T01:00:00Z"));
    let records = list(root).unwrap();
    discard(root, records.first().unwrap()).unwrap();
    assert!(!folder.exists());
}
