//! The archive file (PDF/A): the level of the format a file is written in, with what the format's own check says in words a person can use.

use craft_pdf::write::backend as krilla;
use craft_pdf::write::{WriteError, configuration};
use krilla::configure::{Archival, Configuration, PdfVersion, ValidationError};
use krilla::error::KrillaError;

use super::PublishOptions;
use crate::{ExportError, Failure};

/// A level of PDF/A-2, the archive format of PDF 1.7.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArchiveLevel {
    /// PDF/A-2b: the file looks the same wherever it is opened.
    Basic,
    /// PDF/A-2a: a basic file whose structure can be read aloud, in a language it states.
    Accessible,
}

impl ArchiveLevel {
    /// The level of a file with `options`, written in `language`; `None` for a file that is no archive. A file with tags is accessible when its language is known. With none stated it is
    /// basic, with its tags kept: the language is never guessed.
    pub(super) fn of(options: &PublishOptions, language: Option<&str>) -> Option<ArchiveLevel> {
        options.archive.then_some(if options.tags && language.is_some() { ArchiveLevel::Accessible } else { ArchiveLevel::Basic })
    }

    /// The level's name, as the format writes it.
    pub const fn name(self) -> &'static str {
        match self {
            ArchiveLevel::Basic => "PDF/A-2b",
            ArchiveLevel::Accessible => "PDF/A-2a",
        }
    }

    /// The writer's own check of a file of this level.
    pub(super) fn configuration(self) -> Result<Configuration, Failure> {
        let level = match self {
            ArchiveLevel::Basic => Archival::A2_B,
            ArchiveLevel::Accessible => Archival::A2_A,
        };
        Ok(configuration(PdfVersion::Pdf17, Some(level))?)
    }

    /// Why the writer gave no file, in words: what the drawing holds that the format does not allow.
    pub(super) fn refused(self, error: WriteError) -> Failure {
        if let WriteError::Serialization(inner) = &error
            && let KrillaError::Validation(found) = inner.as_ref()
        {
            let mut reasons: Vec<&str> = found.iter().map(|(error, _)| words(error)).collect();
            reasons.sort_unstable();
            reasons.dedup();
            return ExportError::Encode(format!("the drawing cannot be an archive file ({}): it has {}", self.name(), reasons.join(", "))).into();
        }
        error.into()
    }
}

/// What `error` finds in the drawing, to follow "it has".
fn words(error: &ValidationError) -> &'static str {
    match error {
        ValidationError::TooLongString | ValidationError::TooLongName => "a text that is too long",
        ValidationError::TooLongArray
        | ValidationError::TooLongDictionary
        | ValidationError::TooLargeFloat
        | ValidationError::TooManyIndirectObjects => "more in it than the format holds",
        ValidationError::TooHighQNestingLevel => "shapes nested too deeply",
        ValidationError::ContainsNotDefGlyph(..) => "a letter that its font does not have",
        ValidationError::NoCodepointMapping(..) | ValidationError::InvalidCodepointMapping(..) | ValidationError::UnicodePrivateArea(..) => {
            "a letter that stands for no known character"
        }
        ValidationError::RestrictedLicense(_) => "a font that may not be put in a file",
        ValidationError::NoDocumentLanguage => "no language",
        ValidationError::MissingAltText(_) | ValidationError::MissingAnnotationAltText(_) => "a picture or a link with no alternative text",
        ValidationError::MissingDocumentDate => "no date",
        ValidationError::MissingTagging => "no document structure",
        _ => "something the format does not allow",
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/publish/archive/tests.rs"]
mod tests;
