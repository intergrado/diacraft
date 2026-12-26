//! The lists that say which reasons are not rows, and which files define the errors a person can meet.

use std::path::Path;

use super::{ENGLISH_FOLDER, ERROR_FILES};
use crate::code::i18n::areas::{AREAS, Line, NOT_YET_FOLDER, REASON_AREAS, lines, read_folder};

/// The areas of [`ENGLISH_FOLDER`]: a file for each.
const ENGLISH_AREAS: &[&str] = &["engine-cmd", "engine-draw", "engine-io", "readers", "window"];

/// The lists of the reasons, read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lists {
    /// The path prefixes, from the root, of the places whose faults are not named yet: a text with a fault makes no row until it is mended.
    pub not_yet: Vec<Line>,
    /// The texts that only programs meet, which stay English.
    pub english: Vec<Line>,
    /// The files whose errors' own words are reasons.
    pub files: Vec<Line>,
}

impl Lists {
    /// The lists of the tree at `root`. A list that is not there holds nothing.
    pub fn read(root: &Path) -> Result<Lists, String> {
        let files = match std::fs::read_to_string(root.join(ERROR_FILES)) {
            Ok(text) => lines(ERROR_FILES, &text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(format!("{ERROR_FILES}: {e}")),
        };
        let not_yet = read_folder(root, NOT_YET_FOLDER, REASON_AREAS, AREAS)?;
        Ok(Lists { not_yet, english: read_folder(root, ENGLISH_FOLDER, ENGLISH_AREAS, &[])?, files })
    }

    /// The line of the not-yet lists that covers the file at `path`.
    pub(super) fn waits(&self, path: &str) -> Option<&Line> {
        self.not_yet.iter().find(|prefix| path.starts_with(prefix.text.as_str()))
    }
}
