//! The forms of the file of a chart's people.

use std::path::Path;

/// The forms a file takes, as the end of its name says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Form {
    Csv,
    Xlsx,
}

impl Form {
    /// The form of the file at `path`; `None` for another type.
    pub(crate) fn of(path: &Path) -> Option<Self> {
        let end = path.extension().and_then(|end| end.to_str())?;
        [(Self::Csv, "csv"), (Self::Xlsx, "xlsx")].into_iter().find(|(_, word)| end.eq_ignore_ascii_case(word)).map(|(form, _)| form)
    }
}
