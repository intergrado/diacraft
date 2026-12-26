//! Which shapes and groups hide their text: the words of one are DiaCraft's data, and no characters of the markup, which another program draws.

use diacraft_doc::Shape;

use super::own;
use crate::write::HiddenText;

/// The cell that hides the text of a shape.
pub(crate) const HIDE_TEXT: &str = "HideText";

/// Whether the text of `shape`, on the page with the `ID` `page` (`None` for a shape of a master), is hidden: the caller says it in `hidden` ([`crate::write::WriteOptions::hidden_text`], which
/// counts the `HideText` a shape takes from its master), or the shape holds a `HideText` cell of its own that is not 0.
pub(crate) fn hides_text(shape: &Shape, hidden: &HiddenText, page: Option<u32>) -> bool {
    page.is_some_and(|page| hidden.contains(&(page, shape.id))) || hides_by_its_own_cell(shape)
}

/// Whether `shape` holds a `HideText` cell of its own whose value is a number that is not 0.
pub(crate) fn hides_by_its_own_cell(shape: &Shape) -> bool {
    own::cell_number(&shape.sheet, HIDE_TEXT).is_some_and(|hidden| hidden != 0.0)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/elements/hidden_text/tests.rs"]
mod tests;
