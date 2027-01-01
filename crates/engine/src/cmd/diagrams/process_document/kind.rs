//! The types of file a process document is written as, told by the ending of the file's name.

use std::path::Path;

use crate::process_doc::{FILE_ENDINGS, NO_WORD_HERE, WRITES_WORD};

/// What a path that names no type is refused with, where the build writes a Word document too.
pub(super) const OTHER_TYPE: &str =
    "`path` must name a file that ends in .html, .htm, .pdf or .docx: a process document is written as a web page, a PDF or a Word document";

/// What a path that names no type is refused with, where the build writes no Word document.
pub(super) const OTHER_TYPE_WITHOUT_WORD: &str =
    "`path` must name a file that ends in .html, .htm or .pdf: a process document is written as a web page or a PDF";

/// A type of file a process document is written as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// One web page.
    Html,
    /// A PDF file.
    Pdf,
    /// A Word document.
    Docx,
}

impl Kind {
    /// The type that the ending of `path` names, of those this build writes.
    pub(super) fn of(path: &Path) -> Option<Kind> {
        Kind::among(path, WRITES_WORD)
    }

    /// The type that the ending of `path` names; a Word document only where `writes_word`.
    pub(super) fn among(path: &Path, writes_word: bool) -> Option<Kind> {
        let ending = path.extension()?.to_str()?;
        let (_, word) = FILE_ENDINGS.iter().find(|(name, _)| ending.eq_ignore_ascii_case(name))?;
        let kind = [Kind::Html, Kind::Pdf, Kind::Docx].into_iter().find(|kind| kind.name() == *word)?;
        (writes_word || kind != Kind::Docx).then_some(kind)
    }

    /// What a `path` that names no type of the build is refused with: the words for Word where the build writes none of it, and else the types.
    pub(super) fn refusal(path: &Path, writes_word: bool) -> &'static str {
        if writes_word {
            OTHER_TYPE
        } else if Kind::among(path, true) == Some(Kind::Docx) {
            NO_WORD_HERE
        } else {
            OTHER_TYPE_WITHOUT_WORD
        }
    }

    /// The word that the answer of the command names the type by.
    pub(super) fn name(self) -> &'static str {
        match self {
            Kind::Html => "html",
            Kind::Pdf => "pdf",
            Kind::Docx => "docx",
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/cmd/diagrams/process_document/kind/tests.rs"]
mod tests;
