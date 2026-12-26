use super::*;

#[test]
fn a_select_all_that_left_shapes_out_counts_the_one_as_one_and_writes_every_digit() {
    assert_eq!(left_out_words(1), "The first 5000 shapes of the page are selected, as many as a command takes; 1 is left out.");
    assert_eq!(left_out_words(1000), "The first 5000 shapes of the page are selected, as many as a command takes; 1000 are left out.");
}
