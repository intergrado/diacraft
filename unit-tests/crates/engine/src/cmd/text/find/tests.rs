//! The words a count makes, for 0, 1, 2 and 1,000: what they were before the two sentences of a count stood in one mark.

use super::*;

#[test]
fn the_words_of_a_replace_that_locks_stopped_are_the_words_of_the_count() {
    let layer = "on a locked layer, so nothing was replaced: unlock the layer first";
    let text = "whose text is locked, so nothing was replaced: take the text lock off first";
    let both = "on a locked layer or with a locked text, so nothing was replaced: unlock them first";
    assert_eq!(kept_by_locks(0, 0), format!("0 matches are in shapes {layer}"));
    assert_eq!(kept_by_locks(1, 0), format!("1 match is in a shape {layer}"));
    assert_eq!(kept_by_locks(2, 0), format!("2 matches are in shapes {layer}"));
    assert_eq!(kept_by_locks(1000, 0), format!("1000 matches are in shapes {layer}"));
    assert_eq!(kept_by_locks(0, 1), format!("1 match is in a shape {text}"));
    assert_eq!(kept_by_locks(0, 2), format!("2 matches are in shapes {text}"));
    assert_eq!(kept_by_locks(0, 1000), format!("1000 matches are in shapes {text}"));
    assert_eq!(kept_by_locks(1, 1), format!("2 matches are in shapes {both}"));
    assert_eq!(kept_by_locks(600, 400), format!("1000 matches are in shapes {both}"));
}
