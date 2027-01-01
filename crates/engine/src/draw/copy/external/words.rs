//! Pasted words with their formats, written into the text of shapes: a text box, and the shapes selected.

use std::collections::HashSet;

use diacraft_doc::{Document, ShapeRef};

use crate::draw::protect::{Lock, split_own};
use crate::draw::{Problem, set_texts_at};
use crate::external::Span;
use crate::formatting::format_range;

/// The words a paste writes: the text, and the formats of its stretches, none for plain words.
#[derive(Clone, Copy)]
pub(crate) struct Words<'a> {
    pub(crate) text: &'a str,
    pub(crate) spans: &'a [Span],
}

/// Gives each shape of `places` the words in place of all its text, worked out and routed once, and their formats, which a shape with `LockFormat` does not take. A shape that shows the words
/// already is left, but for one that takes the formats and shows some of the words by a field: it takes them as characters. → whether any changed.
pub(crate) fn put_words(doc: &mut Document, page: u32, places: &[ShapeRef], words: Words<'_>) -> Result<bool, Problem> {
    let formatted = taking_formats(doc, page, places, words.spans)?;
    let paths: HashSet<&[u32]> = formatted.iter().map(|at| at.path.as_slice()).collect();
    let changed = set_texts_at(doc, page, places, words.text, |at| paths.contains(at.path.as_slice()))?;
    Ok(write_formats(doc, page, &formatted, words)? || changed)
}

/// The shapes of `places` that the stretches are written on: none for plain words, and not one with `LockFormat`.
fn taking_formats(doc: &Document, page: u32, places: &[ShapeRef], spans: &[Span]) -> Result<Vec<ShapeRef>, Problem> {
    if spans.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<u32> = places.iter().filter_map(|at| doc.shape(at).map(|shape| shape.id)).collect();
    let free: HashSet<u32> = split_own(doc, page, &ids, Lock::Format)?.0.into_iter().collect();
    Ok(places.iter().filter(|at| doc.shape(at).is_some_and(|shape| free.contains(&shape.id))).cloned().collect())
}

/// Writes the formats of the stretches on the words of `shapes`, **each stretch in one pass over all of them**, so that a paste into many shapes looks at the page once for each stretch and not
/// once for each shape and stretch. → whether anything changed.
fn write_formats(doc: &mut Document, page: u32, shapes: &[ShapeRef], words: Words<'_>) -> Result<bool, Problem> {
    // A mark at the end of the text is no character: a stretch ends where the words that show do.
    let total = words.text.chars().count();
    let mut changed = false;
    for span in words.spans {
        let end = span.end.min(total);
        if span.start < end {
            changed |= format_range(doc, page, shapes, (span.start, end), &span.format)? > 0;
        }
    }
    Ok(changed)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/copy/external/words/tests.rs"]
mod tests;
