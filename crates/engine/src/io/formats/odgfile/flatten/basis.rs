//! What says which shapes of a drawing are the file's, and so are not flattened.

use super::PageBasis;
use diacraft_doc::{Document, Page, Shape};
use diacraft_odg::{HeldPage, ShapeIndex};
use std::collections::HashSet;
use std::sync::Arc;

/// What says which shapes of a drawing are the file's, and so are not flattened.
#[derive(Clone, Copy)]
pub(crate) enum Basis<'a> {
    /// **The file the drawing stands on** (a save into an `.odg`): the index maps the shapes of the file, and every other shape is new. The flag says the file is a flat one (`.fodg`), which has no
    /// document file of DiaCraft's to carry a page cell no attribute holds. The drawing is the one last read from the file or saved into it, when it is known.
    File(&'a ShapeIndex, bool, Option<&'a Document>),
    /// **No file** (a save from the model alone, `diacraft_odg::write_with(doc, None, ..)`): every shape is new to the package that is made, so the file's own are told by
    /// what they hold. **A shape that holds ODF data is in the form a file gives** (it was read from an `.odg`, directly or through a `.diacraft` file: explicit geometry, constants, and
    /// the held names, values and units the writer writes back while their stamps hold), and is left as it is but for the colours a person chose; a shape that holds none was made by
    /// the engine, and is flattened as a new shape of a file is.
    Model,
}

impl<'a> Basis<'a> {
    /// What the basis says of the page at `at`: `None` for a page the file's index does not hold (the page is left as it is).
    pub(super) fn of_page(self, at: usize) -> Option<PageBasis<'a>> {
        match self {
            Basis::File(index, ..) => index.page(at).map(PageBasis::Index),
            Basis::Model => Some(PageBasis::Model),
        }
    }

    /// The page at `at`, whose `ID` is `id`, as the file has it: as a save gave it to the writer, or as it was read.
    pub(super) fn held_page(self, at: usize, id: u32) -> Option<&'a Arc<Page>> {
        let Basis::File(index, _, was) = self else { return None };
        let held = index.page(at)?.held_page().map(HeldPage::page);
        held.or_else(|| was?.pages.iter().find(|page| page.id == id))
    }

    /// The `ID`s of the shapes at the top level of the page of `doc` at `at` that are not the ones the drawing had when it was last read from the file or saved into it: none where that is not known.
    pub(super) fn edited_shapes(self, doc: &Document, at: usize) -> HashSet<u32> {
        let Basis::File(_, false, Some(was)) = self else { return HashSet::new() };
        let Some(page) = doc.pages.get(at) else { return HashSet::new() };
        let Some(before) = was.pages.iter().find(|before| before.id == page.id).filter(|before| !Arc::ptr_eq(before, page)) else {
            return HashSet::new();
        };
        let held: HashSet<*const Shape> = before.shapes.iter().map(Arc::as_ptr).collect();
        page.shapes.iter().filter(|shape| !held.contains(&Arc::as_ptr(shape))).map(|shape| shape.id).collect()
    }
}
