//! The words of a shape that another program shows otherwise than DiaCraft does.

use super::super::hidden_texts;
use super::{Pair, ShapeEdits};
use crate::write::WriteWork;
use crate::write::paragraphs::runs::shown_otherwise;

/// Notes the shape of `pair` for the note of the save ([`crate::SaveNote::TextShownPlain`]) where `edits` write its words or carry them, and they have a format that no attribute says.
/// Words that are hidden are shown by no program.
pub(super) fn note(pair: &Pair<'_>, edits: &ShapeEdits, palette: &dyn Fn(i64) -> Option<String>, work: &mut WriteWork) {
    let written = edits.text.is_some() || edits.delta.as_ref().is_some_and(|delta| delta.text);
    if written && !hidden_texts::is_hidden(pair, work) && shown_otherwise(pair.doc.shape, palette, &mut work.cells_compared) {
        work.said_once.plain_words.insert((pair.page.id, pair.doc.shape.id));
    }
}
