//! AutoFormat As You Type but for the quotation marks: fractions, ordinals, the dash, faces and arrows.

use super::Rules;
use super::characters::{is_dash, is_quote, is_word_char};
use super::draft::Draft;
use super::language::Language;

const FRACTIONS: [(&str, &str); 3] = [("1/4", "¼"), ("1/2", "½"), ("3/4", "¾")];

/// The faces and arrows, in the characters. None ends with another of the table but for a longer one, which stands first.
const SYMBOLS: [(&str, char); 11] = [
    (":-)", '\u{263a}'),
    (":-(", '\u{2639}'),
    (":-|", '\u{1f610}'),
    ("-->", '\u{2192}'),
    ("==>", '\u{21d2}'),
    ("<=>", '\u{21d4}'),
    ("<--", '\u{2190}'),
    ("<==", '\u{21d0}'),
    (":)", '\u{263a}'),
    (":(", '\u{2639}'),
    (":|", '\u{1f610}'),
];

/// Formats what the character just typed ends.
pub(super) fn correct(draft: &mut Draft, rules: &Rules, language: &Language) {
    if rules.fractions && language.is_american() {
        make_fraction(draft);
    }
    if rules.ordinals && language.is_english() {
        raise_ordinal(draft);
    }
    if rules.dashes {
        make_dash(draft);
    }
    if rules.arrows_and_faces {
        make_symbol(draft);
    }
}

/// Whether `c` is one of the faces and arrows this file makes. It ends no word: the rules have read the text before it when it was typed.
pub(super) fn is_symbol(c: char) -> bool {
    SYMBOLS.iter().any(|(_, symbol)| *symbol == c)
}

/// Whether `text` ends with the characters of `end`.
fn ends_with(text: &[char], end: &str) -> bool {
    let count = end.chars().count();
    text.len().checked_sub(count).and_then(|at| text.get(at..)).is_some_and(|tail| tail.iter().copied().eq(end.chars()))
}

/// `1/2` becomes one character when white space or a mark of a sentence follows it. A part of a longer number or of a date (`11/2`, `1/2/26`) stays.
fn make_fraction(draft: &mut Draft) {
    let typed = draft.typed();
    if !(typed.is_whitespace() || is_dash(typed) || is_quote(typed) || matches!(typed, '.' | ',' | ';' | ':' | '!' | '?' | ')' | ']' | '}')) {
        return;
    }
    let Some((written, fraction)) = FRACTIONS.iter().find(|(written, _)| ends_with(draft.before(), written)) else { return };
    let start = draft.end().saturating_sub(written.len());
    let alone = draft.character_before(start).map_or(draft.opens_paragraph(), |c| !is_word_char(c) && !matches!(c, '/' | '.' | ',' | '\\'));
    if alone {
        draft.replace(start..draft.end(), fraction);
    }
}

/// The two letters of an ordinal of English are raised: `1st`, `22nd`, `103rd`, `11th`. The last two digits say which letters are right.
///
/// Adapted from WordCraft's `ordinal_suffix` (`docs/provenance.md`).
fn raise_ordinal(draft: &mut Draft) {
    let (end, before) = (draft.end(), draft.before());
    let Some((number, letters)) = before.split_at_checked(end.saturating_sub(2)) else { return };
    let digits = number.iter().rev().take_while(|c| c.is_ascii_digit()).count();
    let mut last = number.iter().rev().map_while(|c| c.to_digit(10));
    let Some(ones) = last.next() else { return };
    let right = match (last.next(), ones) {
        (Some(1), _) => ['t', 'h'],
        (_, 1) => ['s', 't'],
        (_, 2) => ['n', 'd'],
        (_, 3) => ['r', 'd'],
        _ => ['t', 'h'],
    };
    let start = number.len().saturating_sub(digits);
    let alone = draft.character_before(start).map_or(draft.opens_paragraph(), |c| !is_word_char(c) && c != '.');
    if letters == right && alone && !is_word_char(draft.typed()) {
        draft.raise(end.saturating_sub(2)..end);
    }
}

/// Two hyphens between spaces become an en dash when the word after them ends.
fn make_dash(draft: &mut Draft) {
    let before = draft.before();
    let word = before.iter().rev().take_while(|c| !c.is_whitespace()).count();
    let start = before.len().saturating_sub(word);
    let is_word = before.get(start..).unwrap_or_default().iter().any(|c| c.is_alphanumeric());
    if is_word && !is_word_char(draft.typed()) && ends_with(before.get(..start).unwrap_or_default(), " -- ") {
        draft.replace(start.saturating_sub(3)..start.saturating_sub(1), "–");
    }
}

/// A face or an arrow becomes its character as soon as its last mark is typed, also straight after a word.
fn make_symbol(draft: &mut Draft) {
    let Some((written, symbol)) = SYMBOLS.iter().find(|(written, _)| ends_with(draft.text(), written)) else { return };
    let len = draft.text().len();
    draft.replace(len.saturating_sub(written.len())..len, &symbol.to_string());
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/proof/src/autocorrect/format_as_typed/tests.rs"]
mod tests;
