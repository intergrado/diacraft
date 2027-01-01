//! The words a count makes, for 0, 1, 2 and 1,000: what they were before the two sentences of a count stood in one mark.

use super::*;

#[test]
fn the_note_of_a_filled_list_is_the_words_of_the_count() {
    assert_eq!(filled_words(0), "filled the list with 0 items");
    assert_eq!(filled_words(1), "filled the list with 1 item");
    assert_eq!(filled_words(2), "filled the list with 2 items");
    assert_eq!(filled_words(1000), "filled the list with 1000 items");
}
