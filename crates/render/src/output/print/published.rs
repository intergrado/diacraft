//! What a page becomes when it is published: a sheet as large as the page, the part of it in view, or the page holding the selected shapes.

use std::sync::Arc;

use diacraft_doc::Document;
use kurbo::Rect;

use crate::{PageId, page_paper_size};

use super::{PrintError, Sheet};

/// The whole of `page` as a published page, as large as the page itself. Without `with_background` the background pages are left out.
pub fn published_page(doc: &Document, page: PageId, with_background: bool) -> Result<Sheet, PrintError> {
    let whole = whole_of(doc, page)?;
    Ok(Sheet::picture(page, whole, top_shapes_unless(doc, page, with_background)))
}

/// The part `view` of `page` (page paper inches, y up, what the window shows) as one published page as large as the part. The view is cut to
/// the page; a view that shows none of it, or is not a rectangle of numbers, is refused in words.
pub fn published_view(doc: &Document, page: PageId, view: Rect, with_background: bool) -> Result<Sheet, PrintError> {
    let whole = whole_of(doc, page)?;
    let cut = view.abs().intersect(whole);
    let finite = [view.x0, view.y0, view.x1, view.y1].iter().all(|n| n.is_finite());
    if !(finite && cut.width() > 0.0 && cut.height() > 0.0) {
        return Err(PrintError::NothingInView { name: name_of(doc, page) });
    }
    Ok(Sheet::picture(page, cut, top_shapes_unless(doc, page, with_background)))
}

/// The selected top `shapes` of `page` as one published page of the page's own size, each at its place. The other shapes and the background
/// pages are left out.
pub fn published_selection(doc: &Document, page: PageId, shapes: &[u32]) -> Result<Sheet, PrintError> {
    let whole = whole_of(doc, page)?;
    if shapes.is_empty() {
        return Err(PrintError::NothingSelected);
    }
    Ok(Sheet::picture(page, whole, Some(Arc::from(shapes))))
}

/// The page's rectangle in page paper inches, from its lower left corner.
fn whole_of(doc: &Document, page: PageId) -> Result<Rect, PrintError> {
    if doc.page(page).is_none() {
        return Err(PrintError::NoSuchPage(page));
    }
    let (width, height) = page_paper_size(doc, page).ok_or_else(|| PrintError::NoPageSize { name: name_of(doc, page) })?;
    Ok(Rect::new(0.0, 0.0, width, height))
}

/// Every top shape of `page` when the background pages are to be left out: a sheet given a list of shapes draws those and no background.
fn top_shapes_unless(doc: &Document, page: PageId, with_background: bool) -> Option<Arc<[u32]>> {
    let found = doc.page(page).filter(|_| !with_background)?;
    Some(found.shapes.iter().map(|shape| shape.id).collect())
}

fn name_of(doc: &Document, page: PageId) -> String {
    doc.page(page).map(|p| p.name.to_string()).unwrap_or_default()
}
