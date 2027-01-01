//! The rows of letters, paragraphs and stops that a save to a VSDX file writes for each run of a text (`docs/commands/file.md`): the runs have other numbers than in the drawing, and a row past
//! the first states every cell of its section, with what the letters are drawn with where the drawing says nothing.

use std::cell::{OnceCell, RefCell};

use diacraft_doc::lang::{KeptStyles, LineLetters, Tag, reading_language};
use diacraft_doc::whole_row::{Unsaid, whole_row_cells};
use diacraft_doc::{Document, RowKey, ShapeRef, SheetRef, Text, TextPart, ValueKind, root_face};

use super::super::cells::Same;
use super::super::meter::Stop;
use super::stretches::{Paragraph, split};
use super::{Compare, text_bytes};
use crate::draw::shown_parts;

/// Which of the two drawings a cell is missing in.
#[derive(Clone, Copy)]
pub(super) enum Side {
    Drawing,
    File,
}

/// What the words of the two drawings have where no cell gives them a face or a language, worked out when it is first asked for.
#[derive(Default)]
pub(super) struct UnsaidWords {
    drawing: OnceCell<Words>,
    file: OnceCell<Words>,
    /// The letters of the text of the shape of the drawing that was last asked for.
    letters: RefCell<Option<(ShapeRef, LineLetters)>>,
    /// The kept styles of the drawing, listed once for the whole check.
    kept: KeptStyles,
}

struct Words {
    language: Tag,
    has_the_default_face: bool,
}

impl Words {
    fn of(doc: &Document) -> Words {
        Words { language: reading_language(doc), has_the_default_face: root_face::ours(doc) }
    }
}

impl Compare<'_, '_> {
    /// Whether `value`, which the row `ix` of the section `name` states for the cell `cell`, is what the letters are drawn with on the side that gives them none: **a row past the first says so to state every
    /// cell**, and the first row, or a file whose reader leaves such a cell out, says it by saying nothing.
    pub(super) fn is_stated_to_be_whole(
        &self,
        lacks: Side,
        (name, ix): (&str, u32),
        (cell, kind): (&str, ValueKind),
        value: &str,
    ) -> Result<bool, Stop> {
        if ix == 0 {
            return Ok(false);
        }
        let words = match lacks {
            Side::Drawing => self.unsaid.drawing.get_or_init(|| Words::of(self.before)),
            Side::File => self.unsaid.file.get_or_init(|| Words::of(self.after)),
        };
        let unsaid = Unsaid::under_a_root(words.has_the_default_face, words.language.as_str());
        let assumed = whole_row_cells(name, &unsaid).find(|(of, _)| *of == cell).map(|(_, value)| value);
        Ok(match assumed {
            Some(assumed) => {
                let (wanted, found) = if matches!(lacks, Side::Drawing) { (assumed, value) } else { (value, assumed) };
                self.same(kind, wanted, found)? != Same::No
            }
            None => false,
        })
    }

    /// Whether `found`, a `LangID` that the file states for the run that the drawing has on `Character` row `row` of `sheet`, is the language that the save gives
    /// that run by its letters: the drawing states none for it.
    pub(super) fn is_language_of_the_letters(&self, sheet: &SheetRef, row: u32, found: &str) -> bool {
        let SheetRef::Shape(at) = sheet else { return false };
        let mut held = self.unsaid.letters.borrow_mut();
        if held.as_ref().is_none_or(|(of, _)| of != at) {
            *held = Some((at.clone(), LineLetters::of(&shown_parts(self.before, at), usize::MAX)));
        }
        let language = &self.unsaid.drawing.get_or_init(|| Words::of(self.before)).language;
        held.as_ref().is_some_and(|(_, letters)| {
            letters.language_to_give(self.resolver_before(), sheet, row, language, &self.unsaid.kept).as_deref() == Some(found)
        })
    }

    /// Whether the file has a character of the text on a row of another number than the drawing has it on (**not for an `.odg`**, whose rows are matched by what they say): its rows are then told by the
    /// characters that they format and not by their numbers. Only the paragraphs that came back are asked.
    pub(super) fn has_other_numbers(&mut self, before: Option<&Text>, after: Option<&Text>) -> Result<bool, Stop> {
        let (Some(before), Some(after)) = (before, after) else { return Ok(false) };
        if self.reads_odg() || !(names_rows(before) || names_rows(after)) {
            return Ok(false);
        }
        let bytes = text_bytes(before).saturating_add(text_bytes(after));
        self.step(before.parts.len().saturating_add(after.parts.len()).saturating_add(bytes >> 6))?;
        let same_words = |(wanted, found): &(Paragraph, Paragraph)| wanted.characters == found.characters;
        Ok(split(before).into_iter().zip(split(after)).filter(same_words).any(|(wanted, found)| !wanted.stands_on_the_rows_of(&found)))
    }
}

/// Whether a text names a row other than the first of its section for any characters.
pub(super) fn names_rows(text: &Text) -> bool {
    text.parts.iter().any(|part| matches!(part, TextPart::Cp(ix) | TextPart::Pp(ix) | TextPart::Tp(ix) if *ix != 0))
}

/// The number of a row that is told by one, 0 for any other.
pub(super) fn number_of_row(key: Option<&RowKey>) -> u32 {
    if let Some(RowKey::Ix(ix)) = key { *ix } else { 0 }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/check/compare/whole_rows/tests.rs"]
mod tests;
