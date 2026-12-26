//! A copy that this page holds.

use super::StoredCopy;

/// A copy that this page holds: it wrote it, or the window opened it from the list.
#[derive(Clone, Debug, Default)]
pub(super) struct OwnCopy {
    /// The text of the window's beside the drawing, and the drawing's length, as the database has them.
    pub(super) info: String,
    pub(super) length: u64,
    /// When the database had the drawing as this page had it: `None` until the first write has ended.
    pub(super) since: Option<f64>,
    /// The time that was beside a copy when this page took it from the list.
    pub(super) before: Option<f64>,
}

impl OwnCopy {
    /// The copy `id` with the time `written`, as the database is to have its details.
    pub(super) fn stored(&self, id: &str, written: f64) -> StoredCopy {
        StoredCopy { id: id.to_owned(), info: self.info.clone(), length: self.length, written, ..StoredCopy::default() }
    }
}
