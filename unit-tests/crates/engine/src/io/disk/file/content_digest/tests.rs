use std::cell::Cell;
use std::path::Path;

use super::super::tests::scratch;
use super::*;

/// The bytes of a file of three pieces and a little.
fn long() -> Vec<u8> {
    (0..PIECE * 3 + 100).map(|at| (at % 251) as u8).collect()
}

/// What `work` adds to the count of bytes compared.
fn counted(work: impl FnOnce()) -> u64 {
    let before = COMPARED.with(Cell::get);
    work();
    COMPARED.with(Cell::get) - before
}

#[test]
fn a_file_that_holds_the_bytes_held_is_read_whole_once() {
    let held = long();
    assert_eq!(counted(|| assert!(!differs_from_bytes(&held[..], &held).unwrap())), held.len() as u64);
}

#[test]
fn the_read_stops_at_the_first_piece_that_differs() {
    let held = long();
    let mut now = held.clone();
    now[10] ^= 1;
    assert_eq!(counted(|| assert!(differs_from_bytes(&now[..], &held).unwrap())), PIECE as u64);
}

#[test]
fn a_change_in_the_last_byte_a_longer_file_and_a_shorter_one_all_differ() {
    let held = long();
    let mut last = held.clone();
    *last.last_mut().unwrap() ^= 1;
    let longer = [held.as_slice(), b"x"].concat();
    for now in [&last[..], &longer, &held[..held.len() - 1], &held[..PIECE], b""] {
        assert!(differs_from_bytes(now, &held).unwrap(), "{} bytes", now.len());
    }
}

#[test]
fn a_file_on_the_disk_is_compared_with_the_bytes_held_or_with_the_digest_of_those_that_are_not() {
    let (written, other) = (long(), {
        let mut other = long();
        other[PIECE + 1] ^= 1;
        other
    });
    let path = scratch("content.bin");
    let held = OpenFile::new(&path, written.clone());
    let digest = OpenFile::new(&path, Vec::new()).with_digest_of(&written);
    for file in [&held, &digest] {
        std::fs::write(&path, &written).unwrap();
        assert_eq!(counted(|| assert!(!file.differs_on_disk(&path))), written.len() as u64);
        std::fs::write(&path, &other).unwrap();
        assert!(file.differs_on_disk(&path));
        assert!(file.differs_from(&other));
        assert!(!file.differs_from(&written));
    }
}

#[test]
fn a_file_that_cannot_be_read_does_not_differ_and_nothing_is_compared() {
    let held = OpenFile::new(Path::new("x"), b"bytes".to_vec());
    let folder = scratch("content.folder");
    std::fs::create_dir_all(&folder).unwrap();
    assert_eq!(
        counted(|| {
            assert!(!held.differs_on_disk(&scratch("content.nothing")));
            assert!(!held.differs_on_disk(&folder));
        }),
        0
    );
}

#[test]
fn a_file_outside_the_read_roots_is_not_read() {
    use crate::file_access::{AutomationRoots, confine_automation};
    let base = scratch("content-roots");
    let (inside, outside) = (base.join("in"), base.join("outside"));
    std::fs::create_dir_all(&inside).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("a.bin"), b"other bytes").unwrap();
    let roots = AutomationRoots::new(&[&inside], &[]).unwrap().unwrap();
    let held = OpenFile::new(&outside.join("a.bin"), b"bytes".to_vec());
    assert_eq!(
        counted(|| assert!(!confine_automation(Some(&roots), || held.differs_on_disk(&outside.join("a.bin"))))),
        0,
        "the roots hold for the look as for a read"
    );
    assert!(held.differs_on_disk(&outside.join("a.bin")), "with none in force it is read");
}
