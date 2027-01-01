//! A word with one small typo, written once for the command search and the shape search.
//!
//! One edit is a letter added, a letter left out, a letter changed, or two neighbours swapped. A typed word is near a word when one edit
//! turns it into that word ([`NearWord::is`]) or into the start of it ([`NearWord::starts`]). The first letter is never edited. A word
//! that needs no edit is not near: the exact test has it already. Both words are given folded or lower-cased, as the search reads them,
//! and are walked once, with no table and no allocation.

use crate::fold::is_spaceless;

/// The fewest letters a typed word needs to get the rule.
const MIN_LETTERS: usize = 5;

/// A typed word that may be near a word.
#[derive(Clone, Copy, Debug)]
pub struct NearWord<'a> {
    typed: &'a str,
    /// The bytes of the first letter, which is never edited.
    first: usize,
}

impl<'a> NearWord<'a> {
    /// The typed word, if it gets the rule: five letters or more, no digit and no character of Han, Hiragana or Katakana. A Hangul vowel or
    /// final sign counts no letter, so that a syllable is one letter.
    pub fn of(typed: &'a str) -> Option<NearWord<'a>> {
        if typed.chars().any(|c| c.is_numeric() || is_spaceless(c) || is_halfwidth_katakana(c)) {
            return None;
        }
        if typed.chars().filter(|&c| !continues_a_letter(c)).count() < MIN_LETTERS {
            return None;
        }
        let first = typed.char_indices().skip(1).find(|&(_, c)| !continues_a_letter(c)).map_or(typed.len(), |(at, _)| at);
        Some(NearWord { typed, first })
    }

    /// Whether one edit makes the typed word the start of `word`.
    pub fn starts(&self, word: &str) -> bool {
        self.has_the_first_letter(word) && one_edit(self.typed, word, false)
    }

    /// Whether one edit makes the typed word the whole of `word`.
    pub fn is(&self, word: &str) -> bool {
        self.has_the_first_letter(word) && one_edit(self.typed, word, true)
    }

    fn has_the_first_letter(&self, word: &str) -> bool {
        let Some(rest) = self.typed.get(..self.first).and_then(|first| word.strip_prefix(first)) else {
            return false;
        };
        !rest.chars().next().is_some_and(continues_a_letter)
    }
}

/// Whether one edit after what the two words have in common turns `typed` into `word`, or with `whole` off into the start of it. A word
/// that needs no edit answers no. Looking at the first character that differs is enough: an edit before it can always be made there.
fn one_edit(typed: &str, word: &str, whole: bool) -> bool {
    let same: usize = typed.chars().zip(word.chars()).take_while(|(a, b)| a == b).map(|(c, _)| c.len_utf8()).sum();
    let (Some(typed), Some(word)) = (typed.get(same..), word.get(same..)) else {
        return false;
    };
    if typed.is_empty() && (!whole || word.is_empty()) {
        return false;
    }
    let ends = |typed: &str, word: &str| if whole { typed == word } else { word.starts_with(typed) };
    let mut typed_chars = typed.chars();
    let mut word_chars = word.chars();
    let (first_typed, first_word) = (typed_chars.next(), word_chars.next());
    let (typed_rest, word_rest) = (typed_chars.as_str(), word_chars.as_str());
    // One letter too many was typed, or one was left out.
    if (first_typed.is_some() && ends(typed_rest, word)) || (first_word.is_some() && ends(typed, word_rest)) {
        return true;
    }
    let (Some(first_typed), Some(first_word)) = (first_typed, first_word) else {
        return false;
    };
    // One letter was changed, or two neighbours were swapped.
    ends(typed_rest, word_rest)
        || (typed_chars.next() == Some(first_word) && word_chars.next() == Some(first_typed) && ends(typed_chars.as_str(), word_chars.as_str()))
}

/// A Hangul vowel or final sign, which belongs to the letter before it.
fn continues_a_letter(c: char) -> bool {
    matches!(c, '\u{1160}'..='\u{11FF}')
}

/// Katakana in the half-width form, which folding makes the full-width one.
fn is_halfwidth_katakana(c: char) -> bool {
    matches!(c, '\u{FF66}'..='\u{FF9F}')
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/help/src/near/tests.rs"]
mod tests;
