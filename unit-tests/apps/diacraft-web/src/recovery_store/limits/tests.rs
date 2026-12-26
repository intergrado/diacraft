//! The room the recovery copies take, and how old one gets.

use super::{BEAT_MS, HELD_FOR_MS, KEPT_FOR_MS, MOST_BYTES, MOST_COPIES, MOST_TOTAL, StoredCopy, is_held_by_time, is_old, make_room};

const MIB: u64 = 1 << 20;
const NOW: f64 = 1_790_000_000_000.0;

/// A copy of `mib` MiB that was written `ago` milliseconds before now.
fn copy(id: &str, mib: u64, ago: f64) -> StoredCopy {
    StoredCopy { id: id.to_owned(), length: mib * MIB, written: NOW - ago, ..StoredCopy::default() }
}

fn held(copy: StoredCopy) -> StoredCopy {
    StoredCopy { held: true, ..copy }
}

fn gone(copy: StoredCopy) -> StoredCopy {
    StoredCopy { gone: true, ..copy }
}

/// What goes for a new copy of `mib` MiB.
fn room(copies: &[StoredCopy], mib: u64) -> Option<Vec<String>> {
    make_room(copies, "new", mib * MIB)
}

fn ids(of: &[&str]) -> Option<Vec<String>> {
    Some(of.iter().map(|id| (*id).to_owned()).collect())
}

#[test]
fn the_limits_are_those_of_the_docs() {
    assert_eq!((MOST_BYTES, MOST_COPIES, MOST_TOTAL), (64 * MIB, 32, 160 * MIB));
    assert_eq!((KEPT_FOR_MS, HELD_FOR_MS, BEAT_MS), (2_592_000_000.0, 180_000.0, 60_000));
}

#[test]
fn nothing_goes_while_there_is_room() {
    assert_eq!(room(&[], 64), ids(&[]));
    assert_eq!(room(&[copy("a", 60, 2.0), copy("b", 60, 1.0)], 40), ids(&[]), "160 MiB to the byte");
    assert_eq!(make_room(&[copy("a", 60, 2.0), copy("b", 60, 1.0)], "new", 40 * MIB + 1), ids(&["a"]));
}

/// The rule holds for any size: a new copy of 100 MiB, which the store itself refuses, has the oldest go until it fits.
#[test]
fn the_oldest_go_until_the_new_one_fits() {
    let copies = [copy("young", 40, 1.0), copy("oldest", 40, 9.0), copy("old", 40, 5.0)];
    assert_eq!(room(&copies, 40), ids(&[]));
    assert_eq!(room(&copies, 64), ids(&["oldest"]));
    assert_eq!(room(&copies, 100), ids(&["oldest", "old"]));
    assert_eq!(room(&copies, 160), ids(&["oldest", "old", "young"]));
    assert_eq!(room(&copies, 161), None, "more than there is room for in all");
}

#[test]
fn one_goes_for_the_thirty_third() {
    let mut copies: Vec<StoredCopy> = (0..31).map(|n| copy(&format!("{n:02}"), 0, f64::from(n))).collect();
    assert_eq!(room(&copies, 1), ids(&[]));
    copies.push(copy("31", 0, 31.0));
    assert_eq!(room(&copies, 1), ids(&["31"]));
    assert_eq!(make_room(&copies, "05", MIB), ids(&[]), "one that is written over is not counted twice");
}

#[test]
fn those_not_to_be_offered_again_go_first_and_held_ones_never() {
    let copies = [copy("oldest", 60, 9.0), gone(copy("gone", 60, 1.0)), copy("young", 40, 2.0)];
    assert_eq!(room(&copies, 10), ids(&["gone"]));
    assert_eq!(room(&copies, 64), ids(&["gone", "oldest"]));
    let copies = [held(copy("oldest", 60, 9.0)), copy("old", 60, 5.0), copy("young", 40, 2.0)];
    assert_eq!(room(&copies, 10), ids(&["old"]));
    let copies = [held(copy("a", 60, 9.0)), held(copy("b", 60, 5.0)), copy("free", 0, 2.0)];
    assert_eq!(room(&copies, 64), None, "nothing goes for one that would not fit all the same");
    let copies: Vec<StoredCopy> = (0..32).map(|n| held(copy(&format!("{n:02}"), 0, f64::from(n)))).collect();
    assert_eq!(room(&copies, 1), None);
}

#[test]
fn copies_of_one_time_go_in_the_order_of_their_ids() {
    let copies = [copy("b", 60, 1.0), copy("a", 60, 1.0)];
    assert_eq!(room(&copies, 64), ids(&["a"]));
}

#[test]
fn sizes_that_run_over_end() {
    let huge = StoredCopy { length: u64::MAX, ..copy("huge", 0, 1.0) };
    assert_eq!(room(&[huge.clone(), copy("a", 1, 2.0)], 1), ids(&["a", "huge"]));
    assert_eq!(make_room(&[huge], "new", u64::MAX), None);
}

#[test]
fn a_copy_is_old_after_thirty_days() {
    assert!(!is_old(NOW - KEPT_FOR_MS, NOW));
    assert!(is_old(NOW - KEPT_FOR_MS - 1_000.0, NOW), "thirty days and a second");
    assert!(!is_old(NOW + KEPT_FOR_MS * 2.0, NOW), "the clock went back");
    assert!(!is_old(f64::NAN, NOW));
}

#[test]
fn a_time_holds_a_copy_for_three_minutes() {
    assert!(is_held_by_time(NOW, NOW));
    assert!(is_held_by_time(NOW - HELD_FOR_MS + 1.0, NOW));
    assert!(!is_held_by_time(NOW - HELD_FOR_MS, NOW));
    // The clock went back by an hour since: the copy is offered, and not held for an hour.
    assert!(!is_held_by_time(NOW + 3_600_000.0, NOW));
    assert!(is_held_by_time(NOW + 1_000.0, NOW), "another tab's clock is a little ahead");
    assert!(!is_held_by_time(f64::NAN, NOW));
}
