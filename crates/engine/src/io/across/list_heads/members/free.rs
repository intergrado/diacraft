//! The numbers that the added members of a page take.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPES_PER_PAGE, Shape};

use super::added_in;

/// The numbers of a page: those in use, and the members that the file holds for its shapes, by the number of the shape.
pub(super) struct Free<'f> {
    pub(super) used: HashSet<u32>,
    highest: u32,
    pub(super) held: HashMap<u32, &'f Arc<Shape>>,
}

impl<'f> Free<'f> {
    /// The numbers of the page `page` of `doc`, `None` for one that may be full. `added` has the number of the added member of each master of the file.
    pub(super) fn on(doc: &Document, file: Option<&'f Document>, page: u32, added: &HashMap<u32, u32>) -> Option<Free<'f>> {
        let used: HashSet<u32> = doc.page(page)?.shapes.walk().map(|(shape, _)| shape.id).collect();
        let mut held = HashMap::new();
        for (shape, _) in
            file.and_then(|file| file.page(page)).into_iter().flat_map(|page| page.shapes.walk()).filter(|(shape, _)| !shape.children.is_empty())
        {
            let named = shape.master.map(|master| added.get(&master).copied());
            // One that takes after a master without an added member has none itself.
            if named == Some(None) {
                continue;
            }
            if let Some(member) = added_in(shape, named.flatten()).and_then(|place| shape.children.get(place)) {
                held.entry(shape.id).or_insert(member);
            }
        }
        let highest = used.iter().copied().chain(held.values().map(|member| member.id)).max().unwrap_or(0);
        (used.len() < MAX_SHAPES_PER_PAGE / 2).then_some(Free { used, highest, held })
    }

    /// A number that nothing on the page has, after the highest.
    pub(super) fn next(&mut self) -> Option<u32> {
        self.highest = self.highest.checked_add(1)?;
        self.used.insert(self.highest);
        Some(self.highest)
    }
}
