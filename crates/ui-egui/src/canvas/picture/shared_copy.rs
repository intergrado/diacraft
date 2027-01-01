//! The copy of a drawing that the pictures of its views are drawn from: one for all of them.

use std::sync::Arc;

use diacraft_engine::doc::Document;

use super::Pictures;

impl Pictures {
    /// The copy of `doc` at `revision` that the worker is given: the one it was given last, while that is of this revision.
    pub(super) fn copy_of(&mut self, doc: &Document, revision: u64) -> Arc<Document> {
        if let Some((generation, at, shared)) = &self.doc
            && *generation == self.generation
            && *at == revision
        {
            return Arc::clone(shared);
        }
        let shared = Arc::new(doc.clone());
        self.doc = Some((self.generation, revision, Arc::clone(&shared)));
        shared
    }

    /// Two views of one drawing: the copy of the document that one was drawn from at `revision` serves the other, which then makes none.
    pub(crate) fn share_copy(&mut self, other: &mut Pictures, revision: u64) {
        let copy = |pictures: &Pictures| {
            let doc = pictures.doc.as_ref().filter(|(generation, at, _)| *generation == pictures.generation && *at == revision);
            doc.map(|(.., doc)| Arc::clone(doc))
        };
        match (copy(self), copy(other)) {
            (Some(doc), None) => other.doc = Some((other.generation, revision, doc)),
            (None, Some(doc)) => self.doc = Some((self.generation, revision, doc)),
            _ => {}
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/picture/shared_copy/tests.rs"]
mod tests;
