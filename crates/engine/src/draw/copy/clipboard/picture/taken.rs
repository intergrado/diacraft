//! What a copy keeps for its pictures: taken when the copy is made, shared with the drawing, and never changed.

use super::super::Clipboard;
use super::super::Entry;
use super::Scope;
use crate::draw::arrange::Rect;
use crate::picture_standin::{Budget, OPEN, fill_shown};
use diacraft_doc::Comments;
use diacraft_doc::Connect;
use diacraft_doc::Document;
use diacraft_doc::Page;
use diacraft_doc::ShapeList;
use diacraft_doc::SharedVec;
use std::collections::HashSet;
use std::sync::Arc;

/// What a copy keeps for its pictures: taken when the copy is made, shared with the drawing, and never changed.
#[derive(Debug)]
pub(in crate::draw::copy::clipboard) struct Taken {
    /// The page, and the backgrounds behind it for a whole page, in a drawing that holds what their shapes use.
    pub(super) view: Document,
    pub(super) page: u32,
    pub(super) scope: Scope,
}

impl Taken {
    /// The view of a copy of the shapes `entries` of page `page`, with the rows `connects` between them.
    pub(in crate::draw::copy::clipboard) fn of_shapes(
        doc: &Document,
        page: u32,
        entries: &[Entry],
        connects: &[Connect],
        bounds: Rect,
    ) -> Option<Taken> {
        let held = doc.page(page)?;
        let copied: HashSet<u32> = entries.iter().map(|e| e.shape.id).collect();
        // A page made for the pictures alone: the shapes copied, the page's sheet, and the rows between two of them.
        let alone = Page {
            sheet: Arc::clone(&held.sheet),
            shapes: ShapeList::from_vec(entries.iter().map(|e| Arc::clone(&e.shape)).collect()),
            connects: connects.iter().filter(|c| copied.contains(&c.to_sheet)).cloned().collect(),
            ..Page::new(held.id, "Clipboard")
        };
        let lifts = entries.iter().enumerate().filter_map(|(k, e)| Some((u32::try_from(k).ok()?, e.lifted_by?))).collect();
        // As a paste keeps them: the ends glued to a shape that is copied too.
        let glued = alone.connects.iter().filter_map(|c| Some((c.from_sheet, super::super::end_of(c.from_cell.as_deref())?))).collect();
        Some(Taken { view: view_of(doc, vec![Arc::new(alone)]), page, scope: Scope::Shapes { lifts, glued, bounds } })
    }

    /// The view of a copy of the whole page `page`.
    pub(in crate::draw::copy::clipboard) fn of_page(doc: &Document, page: u32) -> Option<Taken> {
        let held = doc.pages.iter().find(|p| p.id == page)?;
        let mut pages = vec![Arc::clone(held)];
        pages.extend(doc.background_chain(page).into_iter().cloned());
        Some(Taken { view: view_of(doc, pages), page, scope: Scope::Page })
    }

    /// The view of a copy with nothing selected: page `page` and its backgrounds, whose pictures are the box of their shapes.
    pub(in crate::draw::copy::clipboard) fn of_page_shapes(doc: &Document, page: u32) -> Option<Taken> {
        Some(Taken { scope: Scope::PageShapes, ..Taken::of_page(doc, page)? })
    }

    /// Draws the PNG of each picture of the view that lacks one, within `budget`: the view holds the shapes copied, or the page and its backgrounds, and nothing else.
    pub(super) fn draw_pictures(&mut self, budget: &mut Budget) {
        fill_shown(&mut self.view, self.page, budget);
    }
}

impl Clipboard {
    /// The copy with the PNGs that its picture lacks drawn within the bounds of an open: **a copy must not make a person wait** (`docs/commands/clipboard.md`). What those
    /// bounds leave is a box in the picture.
    pub(crate) fn pictured(self) -> Clipboard {
        self.drawn_within(&mut Budget::new(OPEN))
    }

    /// [`Clipboard::pictured`] within `budget`: only the pictures of the shapes copied and of their masters are drawn, and for a copy of a whole page those of its backgrounds too.
    pub(crate) fn drawn_within(mut self, budget: &mut Budget) -> Clipboard {
        if let Some(taken) = Arc::get_mut(&mut self.contents).and_then(|contents| contents.taken.as_mut()).and_then(Arc::get_mut) {
            taken.draw_pictures(budget);
        }
        self
    }
}

/// `doc` with the pages `pages` and none of what a picture does not read.
fn view_of(doc: &Document, pages: Vec<Arc<Page>>) -> Document {
    let mut view = doc.clone();
    view.pages = SharedVec::new();
    for page in pages {
        view.pages.push(page);
    }
    view.comments = Comments::new();
    view.parts = SharedVec::new();
    view
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/copy/clipboard/picture/taken/tests.rs"]
mod tests;
