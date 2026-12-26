//! What a frame keeps of the page it is walking.

use diacraft_doc::SheetRef;

use super::Frame;
use crate::PageId;
use crate::lettering::handwriting::is_handwritten;
use crate::painting::target::Target;

/// What a frame keeps of the page it is walking, read once when the walk of the page begins. A page and the backgrounds under it are walked one after the
/// other, each with its own.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PageNow {
    /// Paper inches to a drawing unit: what a pattern that scales with the page is sized by (`custom_pattern.rs`).
    pub(crate) scale: f64,
    /// Whether the page's words are handwritten.
    pub(crate) handwritten: bool,
}

impl<T: Target> Frame<'_, '_, '_, T> {
    /// Reads what the frame keeps of `page`, which it draws from now on. → the page's scale.
    pub(crate) fn begin_page(&mut self, page: PageId) -> f64 {
        let scale = self.page_scale(&SheetRef::Page(page));
        self.page_now = PageNow { scale, handwritten: is_handwritten(self.cx.doc, page) };
        scale
    }
}

impl Default for PageNow {
    /// No page yet: the words of a frame that walks none, such as a print's header, are not handwritten.
    fn default() -> Self {
        PageNow { scale: 1.0, handwritten: false }
    }
}
