//! The language that DiaCraft gives the Japanese and Chinese letters that it writes into a shape.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::lang::{KeptStyles, LineLetters, Tag, reading_language};
use diacraft_doc::{Cell, CellAddr, DocError, Document, Resolver, RowKey, ShapeRef, SheetRef, TextPart, Value};

use crate::draw::{MAX_TEXT_CHARS, Problem, shape_mut};
use crate::io::export::shape_links::each_shape;

/// What of the text of a shape was written: the ranges of characters, in order and apart.
#[derive(Clone, Copy)]
pub(crate) enum Written<'a> {
    /// The whole text.
    All,
    /// The characters of each range, counted as `shape.set_text` counts them: the results of the fields are none.
    Edited(&'a [(usize, usize)]),
    /// The characters of each range, counted in the text as it is shown: the results of the fields among them.
    Shown(&'a [(usize, usize)]),
}

/// Gives each written run of the text of the shape at `at` of `page` the language of its letters, where no one gave it one ([`LineLetters::language_to_give`]): a `LangID` of its own on the `Character` row of
/// the run. Nothing is written where each run has a language already, so that a command that changes nothing still changes nothing. A kana anywhere in the text as it is now says Japanese.
pub(crate) fn give_letter_language(doc: &mut Document, page: u32, at: &ShapeRef, written: Written<'_>) -> Result<(), Problem> {
    give_letter_language_to_each(doc, &[(page, at, written)])
}

/// Does what [`give_letter_language`] does for each of `shapes`, each with the number of its page: one resolver and one list of the kept styles serve them all.
pub(crate) fn give_letter_language_to_each(doc: &mut Document, shapes: &[(u32, &ShapeRef, Written<'_>)]) -> Result<(), Problem> {
    let wanted: Vec<_> = {
        let (resolver, document, kept) = (Resolver::new(doc), reading_language(doc), KeptStyles::default());
        shapes.iter().map(|&(_, at, written)| languages_of_written(&resolver, &document, &kept, at, written)).collect()
    };
    for (&(page, at, _), wanted) in shapes.iter().zip(wanted) {
        state_languages(doc, page, at, wanted)?;
    }
    Ok(())
}

/// The rows of the text of the shape at `at` that are to get a language for what of it was `written`, each with the language.
fn languages_of_written(resolver: &Resolver<'_>, document: &Tag, kept: &KeptStyles, at: &ShapeRef, written: Written<'_>) -> Vec<(u32, String)> {
    let Some(text) = resolver.document().shape(at).and_then(|shape| shape.text.as_deref()) else { return Vec::new() };
    let letters = LineLetters::of(&text.parts, MAX_TEXT_CHARS);
    if letters.is_empty() {
        return Vec::new();
    }
    let rows = match written {
        Written::All => None,
        Written::Edited(ranges) => Some(rows_of(&text.parts, ranges, false)),
        Written::Shown(ranges) => Some(rows_of(&text.parts, ranges, true)),
    };
    wanted_languages(resolver, document, kept, &SheetRef::Shape(at.clone()), &letters, rows.as_ref())
}

/// Does what [`give_letter_language`] does for the whole text of each shape that `made` names, by the `ID` of its page and its own: for what was made out of a file that states no language. One pass over
/// the shapes.
pub(crate) fn give_letter_languages(doc: &mut Document, made: impl Fn(u32, u32) -> bool) {
    let found = {
        let (resolver, document, kept) = (Resolver::new(doc), reading_language(doc), KeptStyles::default());
        let mut found = Vec::new();
        for page in doc.pages.iter() {
            each_shape(page, |at, shape| {
                let Some(text) = shape.text.as_deref().filter(|_| made(page.id, shape.id)) else { return };
                let letters = LineLetters::of(&text.parts, MAX_TEXT_CHARS);
                if letters.is_empty() {
                    return;
                }
                let wanted = wanted_languages(&resolver, &document, &kept, &SheetRef::Shape(at.clone()), &letters, None);
                found.push((page.id, at, wanted));
            });
        }
        found
    };
    for (page, at, wanted) in found {
        // The walk found the shape, and nothing forbids a cell to what was just made.
        state_languages(doc, page, &at, wanted).ok();
    }
}

/// The rows of `letters`, those of the text of `sheet`, that are to get a language, each with the language: of the `rows` alone where some are named.
fn wanted_languages(
    resolver: &Resolver<'_>,
    document: &Tag,
    kept: &KeptStyles,
    sheet: &SheetRef,
    letters: &LineLetters,
    rows: Option<&BTreeSet<u32>>,
) -> Vec<(u32, String)> {
    letters
        .rows()
        .filter(|row| rows.is_none_or(|rows| rows.contains(row)))
        .filter_map(|row| letters.language_to_give(resolver, sheet, row, document, kept).map(|language| (row, language.to_owned())))
        .collect()
}

/// States `wanted` in the shape at `at` of `page`.
fn state_languages(doc: &mut Document, page: u32, at: &ShapeRef, wanted: Vec<(u32, String)>) -> Result<(), Problem> {
    if wanted.is_empty() {
        return Ok(());
    }
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (row, language) in wanted {
        let cell = CellAddr::in_row("Character", None, RowKey::Ix(row), "LangID");
        // A deleted row reads as gone and takes no cell: its letters stay as they are.
        match sheet.set_cell(&cell, Cell::constant(Value::from_text(&language))) {
            Ok(_) | Err(DocError::Deleted(_)) => {}
            Err(problem) => return Err(Problem::from(problem)),
        }
    }
    Ok(())
}

/// The rows that the characters of `ranges` stand on, in one pass over `parts`. `shown` says that the results of the fields count.
fn rows_of(parts: &[TextPart], ranges: &[(usize, usize)], shown: bool) -> BTreeSet<u32> {
    let mut rows = BTreeSet::new();
    let (mut row, mut at, mut next) = (0_u32, 0_usize, ranges.iter().filter(|(start, last)| start < last).peekable());
    for part in parts {
        let count = match part {
            TextPart::Cp(ix) => {
                row = *ix;
                continue;
            }
            TextPart::Chars(text) => text.chars().count(),
            TextPart::Fld { text, .. } if shown => text.chars().count(),
            _ => continue,
        };
        let end = at.saturating_add(count);
        // The ranges that end before this part are done with.
        while next.peek().is_some_and(|&&(_, last)| last <= at) {
            next.next();
        }
        if next.peek().is_some_and(|&&(start, last)| start < end && last > at) {
            rows.insert(row);
        }
        at = end;
    }
    rows
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/text/letter_language/tests.rs"]
mod tests;
