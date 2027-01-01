//! What an element says in words and in rows, whatever its kind.

use super::model::{Common, Row};

/// What an element says in words and in rows, whatever its kind.
#[derive(Clone, Copy, Default)]
pub(super) struct Says<'s> {
    pub(super) documentation: &'s str,
    pub(super) rows: &'s [Row],
    /// The rows of the page whose plane names the element.
    pub(super) page_rows: &'s [Row],
}

impl<'s> Says<'s> {
    pub(super) fn of(common: &'s Common) -> Says<'s> {
        Says { documentation: &common.documentation, rows: &common.rows, page_rows: &[] }
    }
}
