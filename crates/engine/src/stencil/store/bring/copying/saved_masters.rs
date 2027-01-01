//! The masters that a copy compares, each as a save writes it whatever drawing it goes to.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Master, Sheet};
use diacraft_vsdx::as_saved_alone;

use super::MAX_BRING_NODES;

/// The forms that a save gives masters ([`as_saved_alone`]), each worked out once for a copy.
///
/// **All the forms of a copy are held to one bound**, by what is read for them and by what they hold: a file can give thousands of masters one name, and a save writes seventeen cells for a mark of two
/// letters. Past it there is no form, and a master that only its form would tell counts as another, so that a copy of it is added.
pub(super) struct SavedMasters {
    /// Each master by its address, which stays its own while the map holds it, with its form.
    forms: HashMap<usize, (Arc<Master>, Arc<Master>)>,
    /// How many more shapes, cells, rows, parts of texts and styles may be read or held.
    left: usize,
}

impl SavedMasters {
    /// Forms that read and hold `most` shapes, cells, rows, parts of texts and styles at the most, all together.
    pub(super) fn within(most: usize) -> SavedMasters {
        SavedMasters { forms: HashMap::new(), left: most }
    }

    /// The form of `master`, whose cells are read as `doc` gives them. `None` past the bound, for this one and for each that has none yet.
    pub(super) fn form(&mut self, doc: &Document, master: &Arc<Master>) -> Option<Arc<Master>> {
        let at = Arc::as_ptr(master).addr();
        if let Some((_, form)) = self.forms.get(&at) {
            return Some(Arc::clone(form));
        }
        if self.left == 0 {
            return None;
        }
        self.take(size_of(master).saturating_add(doc.styles.len()))?;
        crate::tally::stencil::master_form_made();
        let form = Arc::new(as_saved_alone(doc, master));
        self.take(size_of(&form))?;
        self.forms.insert(at, (Arc::clone(master), Arc::clone(&form)));
        Some(form)
    }

    /// Takes `size` from what is left. `None` when there is not as much, and then nothing is left.
    fn take(&mut self, size: usize) -> Option<()> {
        let left = self.left.checked_sub(size);
        self.left = left.unwrap_or(0);
        left.map(|_| ())
    }
}

impl Default for SavedMasters {
    fn default() -> SavedMasters {
        SavedMasters::within(MAX_BRING_NODES)
    }
}

/// How many shapes, cells, rows and parts of texts `master` holds.
fn size_of(master: &Master) -> usize {
    let of_sheet = |sheet: &Sheet| {
        let sections = sheet.sections.iter().map(|section| {
            let rows = section.rows.iter().fold(0usize, |size, row| size.saturating_add(1).saturating_add(row.cells.len()));
            rows.saturating_add(1).saturating_add(section.cells.len())
        });
        sections.fold(sheet.cells.len(), usize::saturating_add)
    };
    let mut size = of_sheet(&master.sheet);
    let mut lists = vec![&master.shapes];
    while let Some(list) = lists.pop() {
        for shape in list.iter() {
            let words = shape.text.as_ref().map_or(0, |text| text.parts.len());
            size = size.saturating_add(1).saturating_add(of_sheet(&shape.sheet)).saturating_add(words);
            lists.push(&shape.children);
        }
    }
    size
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/store/bring/copying/saved_masters/tests.rs"]
mod tests;
