//! Which words of a page are handwritten: the mark of a page and of its drawing, and the shapes that keep their
//! face on a handwritten page.

use diacraft_doc::alt_text::STRING_UNIT;
use diacraft_doc::{Cell, Document, RowKey, SectionKey, ShapeRef, Sheet, Value};

use crate::PageId;
use crate::cells::design_sketch::{design_mark, is_ground, is_sketch_paper};
use crate::frames::frame::Frame;
use crate::painting::target::Target;

/// The name of the `User` row that says whether a page is handwritten, on the page's sheet or on the document's: 1 for yes, 0 for no.
pub const HANDWRITING_ROW: &str = "DiaCraftHandwriting";

impl<T: Target> Frame<'_, '_, '_, T> {
    /// Whether the words of the shape at `at` are handwritten: its page is, and it is no part of a page design's ground nor of the Sketch Paper, which keep
    /// their look.
    pub(crate) fn writes_by_hand(&self, at: &ShapeRef) -> bool {
        self.page_now.handwritten && !(1..=at.path.len()).any(|depth| self.keeps_its_face(at, depth))
    }

    /// Whether the shape `depth` steps down the path of `at`, a group above it or itself, is a ground or a piece of the Sketch Paper.
    fn keeps_its_face(&self, at: &ShapeRef, depth: usize) -> bool {
        let Some(path) = at.path.get(..depth) else { return false };
        let shape = self.cx.res.shape(&ShapeRef { owner: at.owner, path: path.to_vec() });
        shape.and_then(|shape| design_mark(&shape.sheet)).is_some_and(|mark| is_ground(mark) || is_sketch_paper(mark))
    }
}

/// Whether the words of `page` are drawn in the handwriting face. The page's own row decides, and the document's where the page has none; only the number 1
/// means yes, so another number, a text and an error mean no, and so does a page that is not there.
pub fn is_handwritten(doc: &Document, page: PageId) -> bool {
    let Some(page) = doc.page(page) else { return false };
    says(&page.sheet).or_else(|| says(&doc.sheet)).unwrap_or(false)
}

/// What the sheet's own row says; `None` for a sheet that holds none.
fn says(sheet: &Sheet) -> Option<bool> {
    let section = sheet.section(&SectionKey::new("User", None)).filter(|section| !section.del)?;
    let row = section.row(&RowKey::name(HANDWRITING_ROW)).filter(|row| !row.del)?;
    Some(row.cells.get("Value").is_some_and(is_one))
}

fn is_one(cell: &Cell) -> bool {
    let is_text = cell.value_is_text("Value") || cell.unit.as_deref() == Some(STRING_UNIT);
    !is_text && cell.error.is_none() && cell.value.as_ref().and_then(Value::number) == Some(1.0)
}
