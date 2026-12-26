//! What a person is told of a file that could not be read from the disk, of one in an old binary format, and of a save that could not record the open stencils.

use crate::error::OpenProblem;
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
