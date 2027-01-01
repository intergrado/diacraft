//! The engine's words as the window says them: a capital letter first and, for a sentence, a full stop at the end.
//!
//! The words may be a translation: a first letter that has no capital stays as it is, and a sentence of Chinese or Japanese ends with the mark of its own script.

use std::borrow::Cow;

use diacraft_i18n::{reason, tidied};

/// The marks a sentence may end with already, which take no full stop after them.
const END_MARKS: [char; 8] = ['.', '!', '?', ':', '\u{2026}', '\u{3002}', '\u{ff01}', '\u{ff1f}'];

/// The most bytes and the most parts of a note that [`reason_joined`] parts.
const MOST_JOINED_BYTES: usize = 2_000;
const MOST_PARTS: usize = 16;

/// The full stop of Chinese and Japanese.
const IDEOGRAPHIC_STOP: char = '\u{3002}';

/// `label: words`, the name of a field before the reason that refuses its value: the label is the window's word already, the reason is looked up.
pub(crate) fn labelled(label: &str, words: &str) -> String {
    format!("{label}: {}", reason(words))
}

/// `text` in the display language, and where the whole has no row, each part of it that the engine joined with `mark` (`"; "`): a note of several sentences.
/// A text with a part that has no row stays in English whole: half of a note in each language is worse than one language. A text longer than [`MOST_JOINED_BYTES`] or of more than [`MOST_PARTS`] parts is not parted: each part is a
/// lookup of its own with its own bound of work, so a text of a file or a program could otherwise hold the window up.
pub(crate) fn reason_joined(text: &str, mark: &str) -> String {
    // A text is translated when it is not the English one as a person would read it, which has lost the names of commands.
    let whole = reason(text);
    if *whole != *tidied(text) || text.len() > MOST_JOINED_BYTES || text.split(mark).nth(MOST_PARTS).is_some() {
        return whole.into_owned();
    }
    let parts: Vec<Cow<'_, str>> = text.split(mark).map(reason).collect();
    let is_said = text.split(mark).zip(&parts).all(|(english, said)| **said != *tidied(english));
    if is_said { parts.join(mark) } else { tidied(text).into_owned() }
}

/// `words` with its first letter a capital, where the letter has one.
pub(crate) fn capitalised(words: &str) -> String {
    let mut chars = words.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

/// `words` as a sentence: without the blanks round it, a capital letter first and a full stop at the end.
pub(crate) fn sentence(words: &str) -> String {
    ended(capitalised(words.trim()))
}

/// `text` with a full stop at its end, unless a mark ends it already.
pub(crate) fn ended(text: String) -> String {
    let is_chinese = text.ends_with(is_ideographic);
    stopped(text, is_chinese)
}

/// `text`, which is the sentence `of` and the names after it, with the full stop of the language of `of` at its end, unless a mark ends it already.
pub(crate) fn ended_after(text: String, of: &str) -> String {
    stopped(text, of.ends_with(is_ideographic))
}

fn stopped(mut text: String, is_chinese: bool) -> String {
    if !text.ends_with(END_MARKS) {
        text.push(if is_chinese { IDEOGRAPHIC_STOP } else { '.' });
    }
    text
}

/// Whether `letter` is of Chinese or Japanese writing: kana, an ideograph, or one of the brackets that close words of them.
fn is_ideographic(letter: char) -> bool {
    matches!(letter, '\u{3005}'..='\u{3011}' | '\u{3041}'..='\u{30ff}' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{ff09}')
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/sentence/tests.rs"]
mod tests;
