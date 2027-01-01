//! The recovery copies of the stencils that are open for editing in one drawing.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use diacraft_engine::Session;
use diacraft_engine::recovery::Subject;

use super::DrawingCopy;

/// The recovery copies of the stencils that are open for editing in one drawing, each by its stencil's id in `stencil.list`. They go with the drawing when another comes to the front, and a
/// drawing with no such stencil holds none.
#[derive(Default)]
pub(crate) struct StencilCopies {
    copies: BTreeMap<String, DrawingCopy>,
    /// Where a stencil stood that was opened from a copy: its next copies name that place, and its Save As starts there. It has no file, so nothing is written over the one at that place.
    places: BTreeMap<String, PathBuf>,
}

impl StencilCopies {
    /// The copy of the stencil `id`, with nothing in it for one that had none.
    pub(super) fn of(&mut self, id: &str) -> &mut DrawingCopy {
        self.copies.entry(id.to_owned()).or_default()
    }

    /// The stencils that have a copy, or wait for the first.
    pub(super) fn ids(&self) -> impl Iterator<Item = &String> {
        self.copies.keys()
    }

    pub(crate) fn iter_mut(&mut self) -> impl Iterator<Item = &mut DrawingCopy> {
        self.copies.values_mut()
    }

    /// Forgets the stencil `id`, whose copy was let go.
    pub(super) fn forget(&mut self, id: &str) {
        self.copies.remove(id);
        self.places.remove(id);
    }

    /// Whether the stencil `id` has a copy in the store.
    pub(super) fn is_stored(&self, id: &str) -> bool {
        self.copies.get(id).is_some_and(|copy| copy.slot_path.is_some() || copy.opened_record.is_some())
    }

    /// Where the stencil `id` stood before it was opened from a copy.
    pub(super) fn place(&self, id: &str) -> Option<&Path> {
        self.places.get(id).map(PathBuf::as_path)
    }

    /// The stencil `id` was opened from a copy of the one at `place`.
    pub(super) fn stood_at(&mut self, id: &str, place: PathBuf) {
        self.places.insert(id.to_owned(), place);
    }

    /// The drawing of `session`, in which the stencils are open, goes to the back: [`DrawingCopy::drawing_was_hidden`] of each that has a copy. The first copy of one that has none is due at once
    /// behind.
    pub(crate) fn drawing_was_hidden(&mut self, session: &Session) {
        for unsaved in session.unsaved_for_recovery() {
            if let Subject::Stencil { id, .. } = &unsaved.subject
                && let Some(copy) = self.copies.get_mut(id)
            {
                copy.drawing_was_hidden(&unsaved.version);
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/recovery/stencil_copies/tests.rs"]
mod tests;
