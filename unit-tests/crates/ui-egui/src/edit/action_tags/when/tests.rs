//! When a page's tag shows. A page cannot be selected, so mode 1 never does. Mode 0 is our reading.

use diacraft_engine::draw::actions::Shows;

use super::page_tag_shows;

/// With the pointer off the page and on it.
fn shown(shows: Shows) -> [bool; 2] {
    [false, true].map(|on_page| page_tag_shows(shows, on_page))
}

#[test]
fn mode_2_shows_always() {
    assert_eq!(shown(Shows::Always), [true; 2]);
}

#[test]
fn mode_0_shows_while_the_pointer_is_over_the_page_or_the_button() {
    assert_eq!(shown(Shows::Pointer), [false, true]);
}

#[test]
fn mode_1_never_shows_on_a_page() {
    assert_eq!(shown(Shows::Selected), [false; 2]);
}
