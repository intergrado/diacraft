//! The settling of a save that gave pages other names, which shows anew only the fields that read a page's name.

use diacraft_doc::Document;

use super::settle_pages;
use crate::draw::Problem;

thread_local! {
    /// How many calls that settle a save which gave pages other names are running one inside another on this thread ([`settle_pages_for_save`]).
    static PAGE_NAMES_ONLY: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// For as long as it lives, the fields of the pages a commit reaches show a page's name alone, as the save that gave pages other names needs ([`settle_pages_for_save`]).
pub(super) struct PageNamesOnly;

impl PageNamesOnly {
    fn enter() -> PageNamesOnly {
        PAGE_NAMES_ONLY.with(|n| n.set(n.get().saturating_add(1)));
        PageNamesOnly
    }

    /// Whether one lives on this thread.
    pub(super) fn is_on() -> bool {
        PAGE_NAMES_ONLY.with(std::cell::Cell::get) > 0
    }
}

impl Drop for PageNamesOnly {
    fn drop(&mut self) {
        PAGE_NAMES_ONLY.with(|n| n.set(n.get().saturating_sub(1)));
    }
}

/// [`settle_pages`] for a save that gave pages other names: **only the fields whose own formula reads a page's name** are worked out and shown anew, while every other field row keeps its
/// value, its format and the words the file held. A person changed no page there: the rename is the writer's ([`crate::draw::fields::refresh_page_name_fields`] does the same for every page).
pub(crate) fn settle_pages_for_save(doc: &mut Document, before: &Document) -> Result<(), Problem> {
    let _names_only = PageNamesOnly::enter();
    settle_pages(doc, before)
}
