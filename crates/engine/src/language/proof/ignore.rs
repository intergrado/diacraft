//! Ignore: the check passes over one word of one shape for as long as the drawing is open.
//!
//! The word is found as the check finds it, so that only a misspelled or repeated word can be passed over, and it is kept with the text round it (`passed.rs`). Nothing is
//! saved and nothing is written into the drawing: it is no undo step.

use diacraft_doc::Document;
use diacraft_doc::lang::Tag;

use super::passed::{Full, MAX_PASSED, Place};
use super::scope::{Reading, place_of};
use super::shape_text::{self, ShapeText};
use super::state::Proofing;
use crate::draw::Problem;

impl Proofing {
    /// Passes over the word at the characters `start..end` of the text of a shape, which the check then does not stop at or mark again. `text` must know its place. Whether
    /// the place is new; the words of what is refused say why.
    pub(crate) fn pass_over(&mut self, text: &ShapeText, start: usize, end: usize, word: &str) -> Result<bool, Problem> {
        let Some(place) = text.place else { return Err(Problem::failed("the text is not of a shape of the drawing")) };
        let found = self.locate(text, false).into_iter().find(|at| at.finding.start == start && at.finding.end == end && at.finding.word == word);
        let Some(found) = found else {
            return Err(Problem::failed(format!(
                "there is no misspelled or repeated word `{}` at characters {start} to {end} of the text",
                crate::error::shown(word)
            )));
        };
        let chars: Vec<char> = text.paragraphs.get(found.paragraph).map(|paragraph| paragraph.text.chars().collect()).unwrap_or_default();
        self.passed
            .pass(place, &chars, found.raw.start, found.raw.end)
            .map_err(|Full| Problem::failed(format!("{MAX_PASSED} places are passed over already: Ignore All leaves a word alone everywhere")))
    }

    /// [`Proofing::pass_over`] for the shape at `place` of `doc`, whose text is read as the check reads it. A shape the check does not read, or that is not there, is refused.
    pub(crate) fn pass_over_in(
        &mut self,
        doc: &Document,
        document: &Tag,
        place: Place,
        start: usize,
        end: usize,
        word: &str,
    ) -> Result<bool, Problem> {
        let at =
            place_of(doc, place.page, place.id, place.nth).ok_or_else(|| Problem::bad(format!("page {} has no shape {}", place.page, place.id)))?;
        let mut reading = Reading::new(doc);
        if reading.standing(place.page, &at).is_none() {
            return Err(Problem::failed(format!("the text of shape {} is not checked", place.id)));
        }
        let text = shape_text::read(&reading.res, &at, document).at(place);
        self.pass_over(&text, start, end, word)
    }
}
