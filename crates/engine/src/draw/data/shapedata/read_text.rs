//! The text of the cells of a row of Shape Data as a call reads it: cut at a length, and charged to the call's budget ([`MAX_READ_BYTES`]).

use super::{MAX_READ_BYTES, MAX_VALUE_CHARS};
use crate::draw::Problem;
use crate::draw::worked::RowView;

/// Cuts `text` at `most` characters, charging the bytes kept to `spent` first; the whole call is refused past [`MAX_READ_BYTES`].
fn take(text: &str, most: usize, spent: &mut usize) -> Result<String, Problem> {
    let end = text.char_indices().nth(most).map_or(text.len(), |(at, _)| at);
    *spent = spent.saturating_add(end);
    if *spent > MAX_READ_BYTES {
        return Err(Problem::failed(format!("the shape's shape data holds more text than is read at once: at most {MAX_READ_BYTES} bytes")));
    }
    Ok(text.get(..end).unwrap_or_default().to_owned())
}

/// The text of cell `name`, read as the picture reads it: a cell that holds a formula and no saved value is what the formula works out to. A cell the row lacks is empty.
pub(super) fn text_of(row: &RowView<'_, '_>, name: &str, most: usize, spent: &mut usize) -> Result<String, Problem> {
    match row.text(name) {
        Some(text) => take(&text, most, spent),
        None => Ok(String::new()),
    }
}

/// The text of cell `name` as [`text_of`] reads it, `None` when the row has no such cell.
pub(super) fn held_text(row: &RowView<'_, '_>, name: &str, most: usize, spent: &mut usize) -> Result<Option<String>, Problem> {
    match row.text(name) {
        Some(text) => take(&text, most, spent).map(Some),
        None => Ok(None),
    }
}

/// The text of the `Value` cell as [`text_of`] reads it, at most [`MAX_VALUE_CHARS`] characters, and whether the cell held more and was cut.
pub(super) fn value_of(row: &RowView<'_, '_>, spent: &mut usize) -> Result<(String, bool), Problem> {
    let Some(text) = row.text("Value") else { return Ok((String::new(), false)) };
    let cut = text.chars().nth(MAX_VALUE_CHARS).is_some();
    take(&text, MAX_VALUE_CHARS, spent).map(|kept| (kept, cut))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data/shapedata/read_text/tests.rs"]
mod tests;
