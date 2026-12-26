//! The words of a shape of the file that the drawing hides: they leave the paragraphs of the markup, which another program draws, for DiaCraft's data.

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeType, Text, TextPart};

use super::super::{Pair, hidden_texts};
use super::{ShapeEdits, last_break, memory_limit, words_of};
use crate::write::elements::picture_words;
use crate::write::paragraphs::text::{MEMORY_WORDS, text_edit_in_markup};
use crate::write::{WriteError, WriteWork};

/// Makes `edits` leave no word of the shape of `pair` in the markup when the drawing hides its text, and says that the data of the shape holds them ([`Tier2Delta::hidden_text`](crate::write::elements::own::Tier2Delta::hidden_text)): the paragraphs
/// the file has of them are emptied, and words typed while they are hidden are written in none. Gives whether it did. **A shape that the save writes nothing of keeps its paragraphs**, so a file that
/// an older version saved is as it was until the shape is edited; a text that is hidden with this save is such an edit, whichever sheet hides it. `room` is what was left for the lists of paragraphs
/// before the edit asked for was made, whose lists are let go.
pub(super) fn leave_the_markup(
    pair: &Pair<'_>,
    edits: &mut ShapeEdits,
    palette: &dyn Fn(i64) -> Option<String>,
    room: u64,
    work: &mut WriteWork,
) -> Result<bool, WriteError> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    if pair.is_group() || words_of(d).is_empty() || !hidden_texts::is_hidden(pair, work) || has_no_place(b, d) {
        return Ok(false);
    }
    let edited = pair.pose_may_differ
        || edits.style.is_some()
        || edits.text.is_some()
        || edits.geo.is_some()
        || edits.delta.is_some()
        || edits.alt.is_some()
        || hidden_texts::hides_otherwise(pair, work) == Some(true);
    if !edited {
        return Ok(false);
    }
    edits.text = None;
    work.memory_room = room;
    if !words_of(b).is_empty() {
        let was_in_data = last_break::was_in_data(pair);
        edits.text = text_edit_in_markup(b, &emptied(d), palette, (&mut work.cells_compared, &mut work.memory_room), was_in_data)
            .map_err(|words| if words == MEMORY_WORDS { memory_limit(work) } else { WriteError::Unsupported(words) })?;
    }
    edits.delta.get_or_insert_default().hidden_text = true;
    Ok(true)
}

/// Whether the shape is a foreign one whose words have no place in the file that a save may write: a change of them is refused, and they are left as they are.
fn has_no_place(old: &Shape, new: &Shape) -> bool {
    (old.kind == ShapeType::Foreign || new.kind == ShapeType::Foreign) && picture_words::refused(old, new).is_some()
}

/// `shape` with the text that the markup holds of a hidden one: a paragraph with no character, on the row of the first paragraph, so that the file's keeps the style it names and has it when the words
/// come back. **The line of a list leaves its list**: another program may draw the mark of a line that has no word.
fn emptied(shape: &Shape) -> Shape {
    let row = first_row(shape);
    let of_a_list =
        shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Paragraph").flat_map(|section| section.rows.iter()).any(|held| {
            held.ix.unwrap_or_default() == row
                && held.cells.get("Bullet").and_then(|cell| cell.value.as_ref()?.number()).is_some_and(|mark| mark != 0.0)
        });
    let text = (!of_a_list).then(|| Arc::new(Text { parts: vec![TextPart::Pp(row)], ..Text::default() }));
    Shape { text, ..shape.clone() }
}

/// The `Paragraph` row of the first paragraph of the text of `shape`: the one in force where the paragraph ends.
fn first_row(shape: &Shape) -> u32 {
    let mut row = 0;
    for part in shape.text.iter().flat_map(|text| text.parts.iter()) {
        match part {
            TextPart::Pp(ix) => row = *ix,
            TextPart::Chars(chars) | TextPart::Hidden(chars) | TextPart::Fld { text: chars, .. } if chars.contains(['\n', '\r']) => return row,
            _ => {}
        }
    }
    row
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/changes/compare/classify_shape/hidden_words/tests.rs"]
mod tests;
