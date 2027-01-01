use super::*;

#[test]
fn a_change_of_shape_that_left_shapes_says_how_many_more_with_the_first_reason() {
    assert_eq!(left_words("shape 2 is locked", 1), "shape 2 is locked");
    assert_eq!(left_words("shape 2 is locked", 2), "shape 2 is locked (1 more shape was left as it is)");
    assert_eq!(left_words("shape 2 is locked", 4), "shape 2 is locked (3 more shapes were left as they are)");
}
