//! When a tag of the page's own sheet shows (`DisplayMode`). Mode 1, while selected, is never on a page, as a page cannot be selected. The rule for mode 0 (the pointer) is our
//! reading, kept here alone, so that a correction is one change.

use diacraft_engine::draw::actions::Shows;

/// Whether a page's tag of `shows` shows: `on_page` says that the pointer is over the paper of the page or over the button of one of its tags.
pub(crate) fn page_tag_shows(shows: Shows, on_page: bool) -> bool {
    match shows {
        Shows::Always => true,
        Shows::Pointer => on_page,
        Shows::Selected => false,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/action_tags/when/tests.rs"]
mod tests;
