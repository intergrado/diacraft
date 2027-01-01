//! The mark of a drawing closed without saving: what is read of whatever stands in its place.

use std::fs;

use super::*;
use crate::files::recovery::store::Slot;
use crate::files::recovery::tests::Scratch;
use crate::work;

fn at(words: &str) -> Timestamp {
    words.parse().unwrap()
}

/// A new slot of a store, and the time its name begins with.
fn slot_and_named_time(root: &Path) -> (Slot, Timestamp) {
    let slot = Slot::create(root).unwrap();
    let named = named_at(slot.path());
    (slot, named)
}

#[test]
fn a_mark_reads_back_and_is_on_the_disk() {
    let temp = Scratch::new("mark");
    let (slot, _) = slot_and_named_time(temp.path());
    assert_eq!(read(slot.path()), None);
    work::reset();
    write(slot.path(), at("2026-12-20T14:05:00Z")).unwrap();
    assert_eq!(read(slot.path()), Some(at("2026-12-20T14:05:00Z")));
    #[cfg(unix)]
    assert_eq!(work::work().folders_synced, 1, "the folder is synced after the mark");
    write(slot.path(), at("2026-12-21T09:00:00Z")).unwrap();
    assert_eq!(read(slot.path()), Some(at("2026-12-21T09:00:00Z")));
    remove(slot.path()).unwrap();
    assert_eq!(read(slot.path()), None);
}

#[test]
fn a_mark_that_cannot_be_read_counts_as_the_time_of_the_slot_s_name() {
    let temp = Scratch::new("mark-hostile");
    for words in [Vec::new(), vec![b'x'; 1_000_000], b"not a time".to_vec(), vec![0xff, 0xfe]] {
        let (slot, named) = slot_and_named_time(temp.path());
        fs::write(slot.path().join(CLOSED), &words).unwrap();
        assert_eq!(read(slot.path()), Some(named), "{} bytes", words.len());
    }
    let (slot, named) = slot_and_named_time(temp.path());
    fs::create_dir(slot.path().join(CLOSED)).unwrap();
    assert_eq!(read(slot.path()), Some(named), "a folder in its place");
    remove(slot.path()).unwrap();
    assert_eq!(read(slot.path()), None, "and the empty folder is taken off");
}

#[test]
fn a_mark_from_far_in_the_future_is_read_as_it_is() {
    let temp = Scratch::new("mark-future");
    let (slot, _) = slot_and_named_time(temp.path());
    fs::write(slot.path().join(CLOSED), "9999-12-30T00:00:00Z").unwrap();
    assert_eq!(read(slot.path()), Some(at("9999-12-30T00:00:00Z")));
}

#[test]
fn a_name_with_no_time_counts_as_now() {
    let before = Timestamp::now();
    let time = named_at(Path::new("recovery---"));
    assert!(time >= before);
}

#[test]
fn a_folder_that_is_no_slot_takes_no_mark() {
    let temp = Scratch::new("mark-elsewhere");
    assert!(write(temp.path(), at("2026-12-20T14:05:00Z")).is_err());
}
