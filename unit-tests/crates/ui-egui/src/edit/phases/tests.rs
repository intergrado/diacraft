use super::*;

#[test]
fn a_page_with_more_shapes_than_the_mouse_selects_counts_the_one_left_out_as_one() {
    assert_eq!(unread_words(1), "This page has more shapes than the mouse can select yet; 1 is left out. The commands still reach it.");
    assert_eq!(unread_words(7), "This page has more shapes than the mouse can select yet; 7 are left out. The commands still reach them.");
}
