//! The root style of a model written from nothing.
//!
//! A drawing the program made (a new one, one read from an `.odg` or from a `.diacraft` file) is written with a style 0 that states what the renderer
//! assumes where no cell on a shape's way says: the whole of it for a new drawing (`diacraft_doc::Document::new_blank`), and for the other models the
//! cells whose absence a reader of a file reads as another value than the assumed one ([`stated`]). A paragraph with no `HorzAlign` is centred here
//! and left-aligned for the reference application, which takes the default of the cell's kind, 0, where the root holds nothing. A root that holds a
//! cell is never changed, and a section it deletes is not brought back. A model that came from a VSDX package is given no text cell
//! ([`came_from_a_package`]), and a save into a file never reaches this module.
//!
//! **The face and the language** (`diacraft_doc::root_face`) are stated for the drawings that module calls its own: one from no VSDX package, and
//! one that reads back from a file a writer of DiaCraft's stated them in. A root that holds one keeps it, but for a `Font` that names no face.
//!
//! The cells are added to the file and not to the caller's model ([`Stated::give_back`]).

use std::sync::Arc;

use diacraft_doc::lang::{Tag, fallback_language, stated_language};
use diacraft_doc::root_text::{Scope, complete};
use diacraft_doc::{Document, Style, root_face};

/// A model with its root completed, and the root as the caller had it.
pub(in crate::write) struct Stated {
    /// The model to write: the caller's with style 0 completed. Nothing else of it is touched, and what it holds is shared with the caller's.
    pub doc: Document,
    /// The root the caller had.
    given: Arc<Style>,
}

impl Stated {
    /// Puts the root the caller had in `read_back`, the model the file reads as, in place of the file's completed one, as the skeleton puts the
    /// caller's font table (`write::run`): the root of the file is the writer's, and not an edit. The model handed back is the baseline of the next
    /// save into the file, so if it held cells the caller's drawing lacks, that save would take them out as an edit; and the caller's own drawing
    /// is not changed by a save.
    pub(in crate::write) fn give_back(&self, read_back: &mut Document) {
        if let Some(at) = read_back.styles.iter().position(|style| style.id == 0) {
            // `at` is a place the list holds, so `set` cannot refuse it.
            let _ = read_back.styles.set(at, Arc::clone(&self.given));
        }
    }
}

/// Whether `doc` was read from a VSDX package, or holds a part of one: the model writer's own definition of a drawing that has a VSDX file behind it (`held::wanted`), apart from the one that
/// is only a drawing with unknown elements of its own. A drawing whose window settings were set, or whose shapes were given objects by a paste, and that holds nothing else of a package
/// ([`diacraft_doc::VsdxHeld::is_of_no_package`]) came from no file. (The test is `diacraft_doc::root_text::came_from_a_vsdx_package`, which the text rows of a save across use too.) Such a model
/// holds the file's own root, which the writer gives no text cell, as a save into the file gives none: whatever that root lacks, the file lacked, and a drawing that reads centred here and
/// left-aligned there is a matter of how the file is read, not of what is written. A drawing made from a built-in template holds a package too, and its root states every cell already.
pub(in crate::write) fn came_from_a_package(doc: &Document) -> bool {
    diacraft_doc::root_text::came_from_a_vsdx_package(doc)
}

/// The model to write for `doc`, or `None` when its root needs nothing: the root is completed to [`Scope::Reading`] for a drawing from no package, and given the face and language cells
/// for a drawing they are DiaCraft's to state ([`root_face::ours`]; `language` when the drawing states none). `None` for a drawing with no style 0.
pub(in crate::write) fn stated(doc: &Document, language: Option<&Tag>) -> Option<Stated> {
    let at = doc.styles.iter().position(|style| style.id == 0)?;
    let given = Arc::clone(doc.styles.get(at)?);
    let reading = if came_from_a_package(doc) { None } else { complete(&given, Scope::Reading) };
    let faced = root_face::ours(doc)
        .then(|| {
            let language = stated_language(doc).or_else(|| language.cloned()).unwrap_or_else(fallback_language);
            root_face::stated(reading.as_ref().unwrap_or(&given), language.as_str())
        })
        .flatten();
    let completed = faced.or(reading)?;
    let mut changed = doc.clone();
    changed.styles.set(at, Arc::new(completed)).ok()?;
    Some(Stated { doc: changed, given })
}
