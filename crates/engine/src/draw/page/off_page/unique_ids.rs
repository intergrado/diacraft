//! The index of the unique ids of a drawing: which shape and which page each one names.

use std::collections::HashMap;

use diacraft_doc::Document;

/// The longest unique id that is read. One is a GUID in braces, 38 characters.
const MAX_ID_BYTES: usize = 128;

/// The shape of a page that each unique id names, and the unique id of each page, both in capitals: an id is compared without regard to letter case.
#[derive(Debug)]
pub(super) struct UniqueIds {
    /// The page and the `ID` of the first shape, in document order, that has the unique id.
    shapes: HashMap<String, (u32, u32)>,
    pages: HashMap<u32, String>,
}

impl UniqueIds {
    /// Reads the ids of the pages and shapes of `doc` in one walk of it.
    pub(super) fn of(doc: &Document) -> UniqueIds {
        crate::tally::draw::twin_index_made();
        let (mut shapes, mut pages) = (HashMap::new(), HashMap::new());
        for page in doc.pages.iter() {
            if let Some(id) = page.sheet.raw.get("UniqueID").and_then(folded) {
                pages.insert(page.id, id);
            }
            for (shape, _) in page.shapes.walk().filter(|(shape, _)| !shape.del) {
                if let Some(id) = shape.raw.get("UniqueID").and_then(folded) {
                    shapes.entry(id).or_insert((page.id, shape.id));
                }
            }
        }
        UniqueIds { shapes, pages }
    }

    /// The page and the `ID` of the shape that `id` names.
    pub(super) fn shape(&self, id: &str) -> Option<(u32, u32)> {
        self.shapes.get(&folded(id)?).copied()
    }

    /// Whether `id` names page `page`.
    pub(super) fn is_page(&self, page: u32, id: &str) -> bool {
        self.pages.get(&page).is_some_and(|held| held.eq_ignore_ascii_case(id))
    }
}

/// `id` as the index holds it. `None` for one that is empty or too long to be an id.
fn folded(id: &str) -> Option<String> {
    (!id.is_empty() && id.len() <= MAX_ID_BYTES).then(|| id.to_ascii_uppercase())
}
