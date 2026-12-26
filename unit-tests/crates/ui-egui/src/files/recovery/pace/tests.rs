//! When the next recovery copy of a drawing in a page is made. No test here reads a clock: every time is given.

use super::*;

const MINUTE: Duration = Duration::from_secs(60);

/// A copy that is due at the second minute, `now` being the time: nothing else holds it.
fn at(now: Duration) -> Pace {
    Pace { now, due: 2 * MINUTE, rest: Duration::ZERO, busy: false, leaving: false }
}

#[test]
fn a_copy_is_made_when_its_time_has_come() {
    assert_eq!(at(Duration::ZERO).wait(), Some(2 * MINUTE));
    assert_eq!(at(MINUTE).wait(), Some(MINUTE));
    assert_eq!(at(2 * MINUTE).wait(), None);
    assert_eq!(at(9 * MINUTE).wait(), None);
}

#[test]
fn a_drag_holds_a_copy_for_a_minute_at_most() {
    let dragging = |now| Pace { busy: true, ..at(now) }.wait();
    assert_eq!(dragging(2 * MINUTE), Some(MINUTE));
    assert_eq!(dragging(3 * MINUTE - Duration::from_millis(1)), Some(Duration::from_millis(1)));
    assert_eq!(dragging(3 * MINUTE), None, "the copy is made during the drag");
}

/// The rest that a long copy earns holds the next one, whatever the interval says.
#[test]
fn a_copy_waits_for_the_rest_of_the_last_one() {
    let rested = |now| Pace { rest: 5 * MINUTE, ..at(now) }.wait();
    assert_eq!(rested(2 * MINUTE), Some(3 * MINUTE));
    assert_eq!(rested(5 * MINUTE), None);
}

#[test]
fn a_page_that_is_left_waits_for_nothing() {
    assert_eq!(Pace { leaving: true, busy: true, rest: 5 * MINUTE, ..at(Duration::ZERO) }.wait(), None);
}

/// A copy that took 400 ms is followed by none for 40 s, and two in a row by none for 80 s: together they stay at a hundredth of the time.
#[test]
fn copies_take_a_hundredth_of_the_time() {
    let cost = Duration::from_millis(400);
    let first = rest_after(Duration::ZERO, MINUTE, cost);
    assert_eq!(first, MINUTE + Duration::from_secs(40));
    assert_eq!(rest_after(first, MINUTE + cost, cost), first + Duration::from_secs(40));
    assert_eq!(rest_after(first, 9 * MINUTE, cost), 9 * MINUTE + Duration::from_secs(40), "a rest that is over counts no more");
}

/// Numbers at the end of the range neither wrap nor panic.
#[test]
fn the_longest_times_are_kept_in_range() {
    assert_eq!(rest_after(Duration::MAX, Duration::MAX, Duration::MAX), Duration::MAX);
    let last = Pace { now: Duration::ZERO, due: Duration::MAX, rest: Duration::MAX, busy: true, leaving: false };
    assert_eq!(last.wait(), Some(Duration::MAX));
}
