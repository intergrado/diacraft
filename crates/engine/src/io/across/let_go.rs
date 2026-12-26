//! The drawing that a save writes, without what a person deleted (`docs/commands/file.md`).
//!
//! The session's drawing keeps every part of its package, so that Undo, Redo and Paste find the document of a deleted shape. **A writer is given a copy without what was let go**, and so is the
//! check after the save. One place decides what that is, by what the shapes named when the drawing was read and what they name now, so no command that takes a shape away has a part in it.

use std::sync::Arc;

use diacraft_doc::Document;

use super::old_thumbnail;

/// The copy of `doc` that a save writes, or `None` when nothing of it was let go: `doc` is written as it is. A drawing may hold parts of a VSDX package and of an OpenDocument one, whichever file it
/// stands on, so both are asked.
pub(crate) fn without(doc: &Document) -> Option<Document> {
    let less = diacraft_vsdx::let_go(doc);
    diacraft_odg::let_go(less.as_ref().unwrap_or(doc)).or(less)
}

/// [`without`] for a writer that is given the drawing shared: the drawing itself when nothing of it was let go.
#[must_use]
pub(crate) fn without_shared(doc: &Arc<Document>) -> Arc<Document> {
    without(doc).map_or_else(|| Arc::clone(doc), Arc::new)
}

/// The copy of `doc` that a `.diacraft` file is written from, or `None` when `doc` is written as it is: [`without`], and without the picture that a file of another format had of its first page when
/// `edited` says that the drawing is not what that file held. `edited` may cost a pass over the drawing, and is asked only when there is such a picture.
pub(crate) fn for_native(doc: &Document, edited: impl FnOnce() -> bool) -> Option<Document> {
    let without = without(doc);
    let given = without.as_ref().unwrap_or(doc);
    if old_thumbnail::is_held(given) && edited() { Some(old_thumbnail::without(given)) } else { without }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/across/let_go/tests.rs"]
mod tests;
