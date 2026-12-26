//! A page that the index of a file holds beside the drawing, and what the page is of the file.

use diacraft_doc::Page;
use std::fmt;
use std::sync::Arc;

/// A page that the index of a file holds beside the drawing, by the pointer it was given: a drawing whose page is the same allocation has not changed it.
#[derive(Clone)]
pub enum HeldPage {
    /// The page as the reader gave it from the file, before anything changed the drawing. No save has made or changed the page since. What a save changed of the document beside it (a style sheet, a
    /// layer) is not in it.
    AsRead(Arc<Page>),
    /// The page as the model had it when a save made or changed it. The file may read as more than this page holds.
    AsSaved(Arc<Page>),
}

impl HeldPage {
    /// The page, whichever of the two it is.
    pub fn page(&self) -> &Arc<Page> {
        match self {
            HeldPage::AsRead(page) | HeldPage::AsSaved(page) => page,
        }
    }

    /// The page when a save held it, and `None` for a page as read.
    pub(crate) fn as_saved(&self) -> Option<&Arc<Page>> {
        match self {
            HeldPage::AsSaved(page) => Some(page),
            HeldPage::AsRead(_) => None,
        }
    }
}

/// Two pages as saved are equal when they are the one page a save was given. **What a page as read holds is left out**: it is the drawing that the read gave beside the index, so two reads are
/// compared by their drawings, and a comparison of their reports does not walk each page a second time.
impl PartialEq for HeldPage {
    fn eq(&self, other: &HeldPage) -> bool {
        match (self, other) {
            (HeldPage::AsRead(_), HeldPage::AsRead(_)) => true,
            (HeldPage::AsSaved(one), HeldPage::AsSaved(other)) => Arc::ptr_eq(one, other),
            _ => false,
        }
    }
}

impl Eq for HeldPage {}

/// Which of the two the page is, and its `ID`. What the page holds is the drawing's, and a report that is printed does not print the drawing.
impl fmt::Debug for HeldPage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let which = match self {
            HeldPage::AsRead(_) => "AsRead",
            HeldPage::AsSaved(_) => "AsSaved",
        };
        f.debug_tuple(which).field(&self.page().id).finish()
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/index/held_page/tests.rs"]
mod tests;
