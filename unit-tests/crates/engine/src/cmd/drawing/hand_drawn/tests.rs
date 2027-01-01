//! The words a count makes, for 0, 1, 2 and 1,000: what they were before the two sentences of a count stood in one mark.

use super::*;

#[test]
fn the_words_of_the_shapes_that_keep_their_setting_are_the_words_of_the_count() {
    assert_eq!(says(0), "0 shapes keep their own sketch setting");
    assert_eq!(says(1), "1 shape keeps its own sketch setting");
    assert_eq!(says(2), "2 shapes keep their own sketch setting");
    assert_eq!(says(1000), "1000 shapes keep their own sketch setting");
}
