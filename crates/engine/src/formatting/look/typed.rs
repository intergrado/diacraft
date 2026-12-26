//! The look of a letter that would be typed at a place with a format: what the window's controls show while a format waits for the next letter.

use diacraft_doc::Document;

use super::{RangeLook, look_of_range};
use crate::draw::{Problem, RangeFormat, TextEdit, apply_text_edits, refuse_locked};
use crate::formatting::TextFormat;

/// The letter that is typed to be read: any letter does.
const LETTER: &str = "x";

/// The look of a letter typed at `at` of the text of shape `id` on a page with `format`: a copy of the drawing takes a letter there, formats it and is read ([`look_of_range`]), so a theme colour,
/// `default` and a face are answered as the drawing will show them. The drawing is left as it was. A shape with `LockFormat` is refused in the words of `text.format`, and so is a place the text does not have.
pub fn typed_look(doc: &Document, page: u32, id: u32, at: usize, format: &TextFormat) -> Result<RangeLook, Problem> {
    refuse_locked(doc, page, id)?;
    let mut copy = doc.clone();
    let after = at.saturating_add(1);
    let typed = TextEdit { start: at, end: at, text: LETTER.to_owned() };
    apply_text_edits(&mut copy, page, id, &[typed], &[RangeFormat { start: at, end: after, format: format.clone() }])?;
    look_of_range(&copy, page, &[id], at, after)
}
