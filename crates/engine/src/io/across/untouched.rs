//! What a save finds in the drawing as the file it goes into holds it. What a step of a save gives the file for other programs is given to what an edit touched, and the rest keeps its bytes.

use std::sync::Arc;

use diacraft_doc::{Document, Page, SharedVec};

/// Whether the pages, the masters, the styles and the themes of the drawing are in the file as they are in the drawing.
pub(super) fn is_the_same_drawing(doc: &Document, file: &Document) -> bool {
    let pages = doc.pages.iter().zip(file.pages.iter());
    is_the_same_beside(doc, file) && doc.pages.len() == file.pages.len() && pages.into_iter().all(|(now, then)| is_the_same_page(now, then))
}

/// Whether what is on no page and may say how words look is in the file as it is in the drawing.
pub(super) fn is_the_same_beside(doc: &Document, file: &Document) -> bool {
    are_the_same(&doc.themes, &file.themes)
        && are_the_same(&doc.styles, &file.styles)
        && are_the_same(&doc.masters, &file.masters)
        && is_the_same(&doc.sheet, &file.sheet)
        && doc.colors == file.colors
}

pub(super) fn is_the_same_page(page: &Page, held: &Page) -> bool {
    is_the_same(&page.sheet, &held.sheet)
        && page.shapes.len() == held.shapes.len()
        && page.shapes.iter().zip(held.shapes.iter()).all(|(now, then)| is_the_same(now, then))
}

fn are_the_same<T: PartialEq>(now: &SharedVec<Arc<T>>, then: &SharedVec<Arc<T>>) -> bool {
    now.len() == then.len() && now.iter().zip(then.iter()).all(|(now, then)| is_the_same(now, then))
}

/// Whether two parts say the same: one and the same part does, which is most of them, and no more is asked of it.
pub(super) fn is_the_same<T: PartialEq>(now: &Arc<T>, then: &Arc<T>) -> bool {
    Arc::ptr_eq(now, then) || now == then
}
