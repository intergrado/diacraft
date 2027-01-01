//! The fills of the shapes a drag holds, read when it begins: whether each shows on white paper (`Item::outlined_paths`).

use std::collections::HashSet;

use diacraft_engine::doc::{Document, MAX_SHAPE_DEPTH, Owner, Resolver, ShapeList, ShapeRef, SheetRef};
use diacraft_engine::draw::worked::Worked;

use crate::edit::overlay::paint::preview_items;
use crate::edit::scene::{Scene, fill_shows};

impl Scene {
    /// Reads, for the shapes `ids` and those that stand for them in a preview (`preview_items`, at most `MAX_PREVIEWED`), whether their fill shows on white paper, so that a white box
    /// with no line is left out of the outline. **Only a shape with a painted path that has no line is read, once for the scene**, and no other shape's cells are.
    pub(in crate::edit) fn read_fills(&self, doc: &Document, ids: &[u32]) {
        let named = ids.iter().filter_map(|id| self.get(*id));
        let shapes = preview_items(self, ids).into_iter().chain(named);
        let mut wanted: HashSet<u32> = shapes.filter(|item| item.asks_fill()).map(|item| item.id).collect();
        if wanted.is_empty() {
            return;
        }
        let Some(page) = doc.page(self.page) else { return };
        let res = Resolver::new(doc);
        let _scope = self.worked.enter();
        let worked = Worked::new(doc);
        let mut found = Vec::new();
        paths_to(&page.shapes, &mut Vec::new(), &mut wanted, &mut found);
        for (id, path) in found {
            let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(self.page), path });
            if let Some(item) = self.get(id) {
                item.fill_shows.set(Some(fill_shows(doc, &res, &worked, &sheet)));
            }
        }
    }
}

/// The paths to the shapes of `list` (whose own path is `path`) whose `ID` is in `wanted`, each taken out of it as it is found, the first in document order.
fn paths_to(list: &ShapeList, path: &mut Vec<u32>, wanted: &mut HashSet<u32>, found: &mut Vec<(u32, Vec<u32>)>) {
    for (at, shape) in list.iter().enumerate() {
        if wanted.is_empty() || path.len() >= MAX_SHAPE_DEPTH {
            return;
        }
        let Ok(at) = u32::try_from(at) else { return };
        path.push(at);
        if wanted.remove(&shape.id) {
            found.push((shape.id, path.clone()));
        }
        paths_to(&shape.children, path, wanted, found);
        path.pop();
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/scene/read/fills/tests.rs"]
mod tests;
