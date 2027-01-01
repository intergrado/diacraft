//! What a person is told of a file that could not be read from the disk, of one in an old binary format, of a VSDX file that is refused, and of a save that could not record the open stencils.

use diacraft_vsdx::VsdxError;

use super::package_problem;
use crate::error::{OpenProblem, shown};
use crate::file::FileError;

/// What a person is told when the file could not be read from disk. Nothing in it is the path.
pub(in crate::cmd) fn can_not_open(e: &FileError) -> String {
    format!("cannot open the file: {e}")
}

/// The kind of trouble a disk error is.
pub(in crate::cmd) fn file_problem(e: &FileError) -> OpenProblem {
    match e {
        FileError::NotFound => OpenProblem::NotFound,
        FileError::Denied => OpenProblem::Denied,
        FileError::NotAFile => OpenProblem::NotAFile,
        FileError::TooLarge { .. } => OpenProblem::FileTooLarge,
        FileError::OutOfMemory => OpenProblem::OutOfMemory,
        FileError::Failed => OpenProblem::Unreadable,
        FileError::Refused(_) => OpenProblem::NotGranted,
    }
}

/// The warning of a save that could not put the list of open stencils in the file: its DiaCraft data is of a version this build does not read, which it keeps as it is and does not
/// interpret.
pub(super) fn not_recorded_words(what: &str) -> String {
    format!(
        crate::said!(
            // i18n: what = template | file
            "the stencils open now were not recorded in the {what}: the file holds DiaCraft data of a version this build does not read, which it keeps as it is"
        ),
        what = &what
    )
}

/// The refusal of an old binary (compound) file, in DiaCraft's words by the file's extension, and whole: a `.vsd` is a drawing, a `.vss` a stencil
/// and a `.vst` a template, each in an older binary format; any other extension is an older binary format or an encrypted package.
/// The class word the reader gives is kept in brackets, as it is for scripts.
pub(super) fn older_binary_words(extension: Option<&str>) -> String {
    let what = extension.and_then(|extension| {
        if extension.eq_ignore_ascii_case("vsd") {
            Some(("drawing", ".vsd"))
        } else if extension.eq_ignore_ascii_case("vss") {
            Some(("stencil", ".vss"))
        } else if extension.eq_ignore_ascii_case("vst") {
            Some(("template", ".vst"))
        } else {
            None
        }
    });
    match what {
        Some((what, extension)) => {
            format!(
                // i18n: what = drawing | stencil | template
                crate::said!("this is a {what} in an older binary format ({extension}), which DiaCraft cannot open yet (ole_with_package_extension)"),
                what = &what,
                extension = &extension
            )
        }
        None => {
            crate::said!("this file is in an older binary format or is an encrypted package, which DiaCraft cannot open (ole_with_package_extension)")
                .to_owned()
        }
    }
}

/// What a person is told when the file is not a drawing we open: by what kind of trouble it is, and then the reader's own words, which hold
/// numbers, class words and part names escaped, and no content. **Words that hold nothing of the file are told whole**, and those that may hold a name or a value of it
/// are cut ([`refusal_shown`]). **A compound file is told what it is by its extension**:
/// the sentence is DiaCraft's own and is not cut, and the reader's class word stays in brackets for scripts.
pub(super) fn refused(e: &VsdxError, extension: Option<&str>) -> String {
    if e.class() == "ole_with_package_extension" {
        return older_binary_words(extension);
    }
    // A file named as a legacy XML drawing, stencil or template that is no archive and holds no XML: its own words, not a word of a ZIP archive.
    if let Some(words) = crate::legacyxmlfile::no_xml_words(e.class(), extension) {
        return words.to_owned();
    }
    let how = match package_problem(e) {
        OpenProblem::NotAPackage => crate::said!("this is not a drawing file"),
        OpenProblem::TooBig => crate::said!("this file is too big to open safely"),
        _ => crate::said!("this file is damaged"),
    };
    // Words that open with the lead the engine gives already say it once.
    let words = match e {
        VsdxError::NoDrawingParts(why) => (*why).to_owned(),
        _ => e.to_string(),
    };
    refusal_shown(&format!("{how} ({}): {}", e.class(), crate::error::after_lead(how, &words)), e.quotes_the_file())
}

/// `told`, what a person is told of a refusal, whole up to 300 characters when nothing of the file is in it, and cut to 64 as other text of a file is when something may be.
pub(super) fn refusal_shown(told: &str, quotes_the_file: bool) -> String {
    if quotes_the_file { shown(told) } else { crate::shown(told, 300) }
}
