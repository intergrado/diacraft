//! The text before the caret while the rules work on it.

use std::ops::Range;

use super::characters::{is_dash, is_letter, is_quote, is_word_char};
use super::{Fix, MAX_BEFORE_CHARS, Typed};

/// The text before the caret while the rules work on it: each rule reads what the rule before it left, and at the end the difference from the text given is the [`Fix`].
pub(super) struct Draft {
    /// The text as given, cut to its last [`MAX_BEFORE_CHARS`] characters.
    given: Vec<char>,
    /// The same text with the corrections so far.
    text: Vec<char>,
    /// Where the character just typed, or what became of it, stands in `text`.
    end: usize,
    typed: char,
    /// The characters of the text given that were cut off its start.
    cut: usize,
    opens_paragraph: bool,
    /// The letters to raise, in `text`.
    raised: Option<Range<usize>>,
}

impl Draft {
    /// `None` when no character stands before the caret.
    pub(super) fn of(typed: &Typed<'_>) -> Option<Draft> {
        let cut = typed.before.chars().count().saturating_sub(MAX_BEFORE_CHARS);
        let given: Vec<char> = typed.before.chars().skip(cut).collect();
        let last = *given.last()?;
        let end = given.len().saturating_sub(1);
        Some(Draft { text: given.clone(), given, end, typed: last, cut, opens_paragraph: typed.paragraph_start && cut == 0, raised: None })
    }

    /// The whole text, with the character just typed.
    pub(super) fn text(&self) -> &[char] {
        &self.text
    }

    /// The text before the character just typed.
    pub(super) fn before(&self) -> &[char] {
        self.text.get(..self.end).unwrap_or_default()
    }

    /// Where [`Draft::before`] ends.
    pub(super) fn end(&self) -> usize {
        self.end
    }

    /// The character just typed, as it was typed.
    pub(super) fn typed(&self) -> char {
        self.typed
    }

    /// What stands in the place of the character just typed: a curly quotation mark for a straight one, with a space in some languages.
    pub(super) fn typed_text(&self) -> &[char] {
        self.text.get(self.end..).unwrap_or_default()
    }

    /// The character before place `at`. `None` at the start of the text.
    pub(super) fn character_before(&self, at: usize) -> Option<char> {
        self.text.get(at.checked_sub(1)?).copied()
    }

    /// Whether the text begins where its paragraph does.
    pub(super) fn opens_paragraph(&self) -> bool {
        self.opens_paragraph
    }

    /// Where the run of letters that ends at the character just typed starts: [`Draft::end`] when no letter stands there.
    pub(super) fn word_start(&self) -> usize {
        self.end.saturating_sub(self.before().iter().rev().take_while(|c| is_letter(**c)).count())
    }

    /// Whether a word may begin at place `at`: at the start of the paragraph, and after white space, an opening bracket, a hyphen, a dash or an opening quotation mark. The
    /// start of a longer paragraph's end is no such place, since the word may have begun before it.
    pub(super) fn begins_word(&self, at: usize) -> bool {
        let Some(last) = self.character_before(at) else { return self.opens_paragraph };
        if is_quote(last) {
            // The mark after a word is an apostrophe or closes a quotation.
            return self.character_before(at.saturating_sub(1)).map_or(self.opens_paragraph, |c| !is_word_char(c));
        }
        last.is_whitespace() || is_dash(last) || matches!(last, '(' | '[' | '{' | '¿' | '¡')
    }

    /// Puts `with` in the place of `range`, and moves what is counted in the text along.
    pub(super) fn replace(&mut self, range: Range<usize>, with: &str) {
        if range.start > range.end || range.end > self.text.len() {
            return;
        }
        let filled = range.start.saturating_add(with.chars().count());
        // A place past the range moves with the text after it, and one inside goes to its start.
        let moved = |at: usize| at.checked_sub(range.end).map_or(at.min(range.start), |past| filled.saturating_add(past));
        self.end = moved(self.end);
        self.raised = self.raised.take().map(|raised| moved(raised.start)..moved(raised.end));
        self.text.splice(range, with.chars());
    }

    /// Raises the letters of `range`.
    pub(super) fn raise(&mut self, range: Range<usize>) {
        self.raised = Some(range);
    }

    /// The least change that makes the text given into the draft, with the letters raised. `None` when neither a letter changed nor one is raised.
    pub(super) fn into_fix(self) -> Option<Fix> {
        let superscript = self.raised.as_ref().map(|r| (r.start.saturating_add(self.cut), r.end.saturating_add(self.cut)));
        let head = self.given.iter().zip(&self.text).take_while(|(a, b)| a == b).count();
        let room = self.given.len().min(self.text.len()).saturating_sub(head);
        let tail = self.given.iter().rev().zip(self.text.iter().rev()).take(room).take_while(|(a, b)| a == b).count();
        let (from, to) = (head, self.given.len().saturating_sub(tail));
        let changed = self.text.get(head..self.text.len().saturating_sub(tail)).unwrap_or_default();
        if from == to && changed.is_empty() {
            let raised = self.raised?;
            let text = self.text.get(raised)?.iter().collect();
            let (from, to) = superscript?;
            return Some(Fix { from, to, text, superscript });
        }
        Some(Fix { from: from.saturating_add(self.cut), to: to.saturating_add(self.cut), text: changed.iter().collect(), superscript })
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/proof/src/autocorrect/draft/tests.rs"]
mod tests;
