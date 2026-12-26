//! The outline that a save writes for a shape of the file that has no width or no height.

use diacraft_doc::Sheet;

use super::shown::stand_in;
use super::{NewOutline, PageWindow, written_outline};

/// Whether the shape has no width or no height, so that no share of that side says where a point of its outline is.
pub(crate) fn is_flat(sheet: &Sheet) -> bool {
    ["Width", "Height"].into_iter().any(|side| sheet.cell(side).and_then(|cell| cell.value.as_ref()?.number()) == Some(0.0))
}

/// **The outline that a save writes into the custom shape the file has**: [`written_outline`]. For a flat shape whose rows no path says it is the outline that the first save of such a shape writes
/// ([`stand_in`]): on a frame with no height that is the line the shape draws, and its rows ride in DiaCraft's data.
pub(crate) fn outline_in_file(sheet: &Sheet, window: Option<PageWindow>) -> Result<NewOutline, &'static str> {
    written_outline(sheet, window).or_else(|words| if is_flat(sheet) { Ok(standing_in(sheet)) } else { Err(words) })
}

/// The outline that stands for the rows of `sheet`.
fn standing_in(sheet: &Sheet) -> NewOutline {
    NewOutline { path: stand_in(sheet).to_owned(), subpaths: 1, reader_form: false, rows: 0, aligned: false }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/geometry/flat/tests.rs"]
mod tests;
