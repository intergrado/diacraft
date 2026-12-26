//! Which of two sessions has the newer copy: one takes it from the other, never each from each, and never the same copy twice.

use super::is_newer;

/// Any two sessions with a copy or without: at most one of them takes the other's, and once it has, neither takes it again. A session with nothing copied gives nothing.
#[kani::proof]
fn of_two_sessions_one_takes_the_copy_and_only_once() {
    let (one, other): (Option<u64>, Option<u64>) = (kani::any(), kani::any());
    let (gives, takes) = (is_newer(one, other), is_newer(other, one));
    assert!(!(gives && takes));
    // With neither newer, both have the same copy or none.
    assert!(gives || takes || one == other);
    assert!(!gives || one.is_some());
    if gives {
        // The session that takes the copy has its number from then on.
        let other = one;
        assert!(!is_newer(one, other) && !is_newer(other, one));
    }
    kani::cover!(gives & other.is_none(), "any copy is newer than none");
    kani::cover!(gives & other.is_some(), "a newer copy");
    kani::cover!((one == other) & one.is_some(), "the copy both have");
}

/// Any three sessions: the copy that is newer than the second's, which is newer than the third's, is newer than the third's. So a window that asks each session in turn ends with the newest.
#[kani::proof]
fn the_newest_of_three_copies_is_newer_than_each() {
    let (one, two, three): (Option<u64>, Option<u64>, Option<u64>) = (kani::any(), kani::any(), kani::any());
    assert!(!(is_newer(one, two) && is_newer(two, three)) || is_newer(one, three));
    kani::cover!(is_newer(one, two) & is_newer(two, three), "three copies, one after the other");
}
