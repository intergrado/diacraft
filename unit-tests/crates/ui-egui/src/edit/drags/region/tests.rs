use super::*;

#[test]
fn a_selection_that_could_not_read_every_shape_counts_the_one_left_out_as_one() {
    assert_eq!(unread_words(1), "This page has more shapes than a selection reads; 1 was left out. The commands still reach it.");
    assert_eq!(unread_words(3), "This page has more shapes than a selection reads; 3 were left out. The commands still reach them.");
}
