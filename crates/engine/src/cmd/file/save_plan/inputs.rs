//! What the phases of a VSDX save read of what the session gave it.

use std::sync::Arc;

use diacraft_doc::root_face::taken_out_of_the_rows;
use diacraft_doc::{Document, package_names_diacraft};
use diacraft_vsdx::{OriginalBytes, WriteOptions};

use super::writer_doc::WriterDoc;
use crate::across::Options;
use crate::file::OpenFile;

/// What the session gave the save: the drawing, its file and baseline, and the options of the write.
pub(super) struct Inputs {
    pub doc: Arc<Document>,
    pub source: Option<OpenFile>,
    pub baseline: Option<Arc<Document>>,
    /// The baseline as a splice compares the drawing with it: without the parts the file holds as embeddings (`natively`).
    pub spliced_baseline: Option<WriterDoc>,
    /// The same as an opening gives it to the drawing, where that is another ([`as_opened`]).
    pub as_opened: Option<Document>,
    pub from_model: bool,
    pub natively: Arc<[Arc<str>]>,
    pub content_unchanged: bool,
    pub earlier: Options,
    pub asked: Options,
    pub macro_enabled: bool,
    pub write_options: WriteOptions,
    pub held_time: Option<Arc<str>>,
}

impl Inputs {
    /// The file a splice is made into, with the model it reads as when the session has it; `None` for a file written from the model, and for a drawing with no file.
    pub(super) fn original(&self) -> Option<OriginalBytes<'_>> {
        let source = self.source.as_ref().filter(|_| !self.from_model)?;
        Some(OriginalBytes { bytes: source.bytes(), baseline: self.spliced_baseline.as_ref().map(WriterDoc::doc) })
    }

    /// The drawing that the file of a splice reads as, for the steps that ask what an edit changed since.
    pub(super) fn file(&self) -> Option<&Document> {
        self.as_opened.as_ref().or(self.spliced_baseline.as_ref().map(WriterDoc::doc))
    }
}

/// `file`, the drawing that a file reads as, as the opening of it gives it to `doc`: without the default face that the file states in the rows of letters, on each page and master that `doc` does not hold as
/// the file does. **The steps of a save take a page that differs from the file's for one that was edited**, and measure its words anew; the writer compares the file with all that it holds. `None` where nothing is another.
pub(super) fn as_opened(file: &Document, doc: &Document) -> Option<Document> {
    let mut opened = file.clone();
    taken_out_of_the_rows(&mut opened, file.vsdx.as_deref().is_some_and(|package| package_names_diacraft(&package.props_rest)));
    let mut is_another = false;
    for (at, held) in file.pages.iter().enumerate() {
        if opened.pages.get(at).is_none_or(|page| Arc::ptr_eq(page, held)) {
            continue;
        }
        // (`at` is a place the list holds, so `set` cannot refuse it.)
        let stays = doc.page(held.id).is_some_and(|page| *page == **held) && opened.pages.set(at, Arc::clone(held)).is_ok();
        is_another |= !stays;
    }
    for (at, held) in file.masters.iter().enumerate() {
        if opened.masters.get(at).is_none_or(|master| Arc::ptr_eq(master, held)) {
            continue;
        }
        let stays = doc.master(held.id).is_some_and(|master| master == held) && opened.masters.set(at, Arc::clone(held)).is_ok();
        is_another |= !stays;
    }
    is_another.then_some(opened)
}
