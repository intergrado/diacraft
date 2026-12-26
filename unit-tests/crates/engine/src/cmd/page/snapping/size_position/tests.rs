//! The words a count makes, for 0, 1, 2 and 1,000: what they were before the two sentences of a count stood in one mark.

use super::*;

#[test]
fn the_words_of_the_shapes_let_go_are_the_words_of_the_count() {
    assert_eq!(released_words(0), "0 shapes held to the guide were let go where they stand");
    assert_eq!(released_words(1), "1 shape held to the guide was let go where it stands");
    assert_eq!(released_words(2), "2 shapes held to the guide were let go where they stand");
    assert_eq!(released_words(1000), "1000 shapes held to the guide were let go where they stand");
}
