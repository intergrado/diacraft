//! What the phases of a VSDX save read of what the session gave it.

use std::sync::Arc;

use diacraft_doc::Document;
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
}
