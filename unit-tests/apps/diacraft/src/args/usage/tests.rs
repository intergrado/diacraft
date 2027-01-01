use super::*;

/// The help of the window's program is these bytes, to a pipe and to a terminal alike: it has no paint and breaks its own lines. A change of the help on purpose writes the new page here.
#[test]
fn the_english_page_is_the_page_of_before() {
    assert_eq!(plain(), include_str!("english.txt"));
}
