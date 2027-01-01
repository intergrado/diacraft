//! Kani harness of the place in a text that is one of the words a person edits.

use super::*;

/// [`before_the_mark`], for **every** place and length: only the place one past the words of a text with a mark changes, to the one before the mark. So a place of the whole text, which is at
/// most one past its words, is never past the words.
#[kani::proof]
fn only_the_place_behind_the_mark_goes_before_it() {
    let (at, last): (usize, usize) = (kani::any(), kani::any());
    let has_mark: bool = kani::any();
    let place = before_the_mark(at, last, has_mark);
    if has_mark && at.checked_sub(1) == Some(last) {
        assert!(place == last);
    } else {
        assert!(place == at);
    }
    if has_mark && at <= last.saturating_add(1) {
        assert!(place <= last);
    }
    kani::cover!((last == 0) & (place != at), "a text that is a mark alone");
    kani::cover!((at == usize::MAX) & (last == usize::MAX) & has_mark, "the largest number");
}
