//! What a person is told of an OpenDocument file that is another kind of document, such as a presentation named `.odg`: what it is, and not the words of another format's reader.

use diacraft_odg::OtherKind;

use crate::EngineError;
use crate::error::{ImportRefusal, OpenProblem, cannot_import};

/// The words that say what `kind` is, whole and with the class word of the refusal.
pub(crate) fn words(kind: OtherKind) -> String {
    let what = match kind {
        OtherKind::Presentation => "a presentation",
        OtherKind::Spreadsheet => "a spreadsheet",
        OtherKind::Text => "a text document",
        OtherKind::Chart => "a chart",
        OtherKind::Formula => "a formula",
        OtherKind::Image => "an image",
        OtherKind::Database => "a database",
    };
    format!(
        // i18n: what = a presentation | a spreadsheet | a text document | a chart | a formula | an image | a database
        crate::said!("this is {what}, not a drawing (not_a_drawing)"),
        what = what
    )
}

/// The refusal of a file of `kind`. Its words are the person's too: a window shows them and not only that the file is no drawing it opens.
pub(crate) fn refusal(cmd: &str, kind: OtherKind) -> EngineError {
    cannot_import(cmd, OpenProblem::NotAPackage, Some(ImportRefusal::Refused), words(kind))
}

/// The words for the file `bytes`, when its own type says that it is an OpenDocument document of another kind, as a package or as a flat file; `None` for any other file.
#[must_use]
pub fn words_of(bytes: &[u8]) -> Option<String> {
    diacraft_odg::other_kind(bytes).map(words)
}
