//! What a save tells its session once the file is on the disk.

use diacraft_doc::Document;

use crate::file::{FileFormat, OpenFile};
use crate::session::Recorded;

/// The format of the file a drawing stood on when a save across wrote it to a file of another format and the drawing could not become what that file reads as ([`SavedFile::in_the_form_of`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Crossed {
    /// `None` for a drawing that had no file of a type.
    pub from: Option<FileFormat>,
}

/// What a save tells its session once the file is on the disk: data, made where the save was made, so that the session does nothing but take it.
pub(crate) struct SavedFile {
    /// The file the drawing stands on from now on.
    pub file: OpenFile,
    /// The model the next save compares the drawing with.
    pub baseline: Document,
    /// What the drawing becomes, as no undo step; `None` where it stays the drawing that was saved.
    pub adopted: Option<Document>,
    /// Set when the drawing that was saved, if it does not become [`SavedFile::adopted`], cannot be spliced into the file: it holds things in the form of another format.
    pub crossed: Option<Crossed>,
    /// The time and the content stamp the save records.
    pub recorded: Recorded,
}

impl SavedFile {
    /// The drawing stays as it was saved, and `baseline` is what the file reads as.
    pub(crate) fn of(file: OpenFile, baseline: Document) -> SavedFile {
        SavedFile { file, baseline, adopted: None, crossed: None, recorded: Recorded::default() }
    }

    /// The drawing becomes `adopted`.
    pub(crate) fn adopting(adopted: Document, file: OpenFile, baseline: Document) -> SavedFile {
        SavedFile { adopted: Some(adopted), ..SavedFile::of(file, baseline) }
    }

    /// The drawing has the form that a drawing of a `from` file has, and what it becomes has the form of the file written: until it does, a save writes the file whole.
    pub(crate) fn in_the_form_of(self, from: Option<FileFormat>) -> SavedFile {
        SavedFile { crossed: Some(Crossed { from }), ..self }
    }

    /// The save records `recorded` on the drawing.
    pub(crate) fn recording(self, recorded: Recorded) -> SavedFile {
        SavedFile { recorded, ..self }
    }
}
