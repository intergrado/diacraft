//! The row that keeps the words of a shape's text whole: `User.DiaCraftWrap` (a project rule).
//!
//! The draw.io reader writes it and nothing else does. The renderer and the text measures (`TEXTWIDTH`, `TEXTHEIGHT`) read it by the cell and the test here, so
//! that a text measured is the text drawn.

use std::sync::LazyLock;

use crate::{CellAddr, RowKey};

/// The name of the row.
pub const ROW: &str = "DiaCraftWrap";

/// The cell that says whether the words stay whole: the row's `Value`. A master's counts for its instances, as any `User` row does.
pub fn cell() -> &'static CellAddr {
    static CELL: LazyLock<CellAddr> = LazyLock::new(|| CellAddr::in_row("User", None, RowKey::name(ROW), "Value"));
    &CELL
}

/// Whether a cell that reads as `number` (`None` for one that is missing, or is a text or an error) keeps the words whole: 1 does, and nothing else.
pub fn keeps_words_whole(number: Option<f64>) -> bool {
    number == Some(1.0)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/doc/src/text_wrap/tests.rs"]
mod tests;
