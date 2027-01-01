//! Whether a name in the text of a formula begins where it stands, for a scan that reads the text and makes no tree.
//!
//! The parser passes over white space of any script before a name, and reads an operator in underscores with no blank round it (`5_GT_Width`).
//! Any other letter, digit, point, bracket or quote before a name makes it a part of something longer.

use crate::literal_marks::ends_underscored_operator;
use crate::parser::is_name_char;

/// How long an operator in underscores is.
const OPERATOR_BYTES: usize = 4;

/// The most characters that are looked at before an operator: enough for some fifty numbers compared with no blank between them, and few enough for a text of nothing but operators.
const MAX_LOOK_BACK: usize = 256;

/// Whether a name that stands at the byte `at` of `source` begins there: nothing before it joins it to a longer name, a path, an index or a quote. `false` for a place that is
/// not in the text or not between two characters.
pub fn starts_name(source: &str, at: usize) -> bool {
    let Some(before) = source.get(..at) else { return false };
    match before.chars().next_back() {
        None => true,
        Some('_') => follows_underscored_operator(source, at),
        Some(c) if c.is_ascii() => !(c.is_ascii_alphanumeric() || matches!(c, '.' | '[' | ']' | '\'' | '"')),
        // A letter of another script is one of a longer name.
        Some(c) => c.is_whitespace(),
    }
}

/// Whether an operator in underscores (`_LT_` to `_NE_`, in any case) ends at the byte `at` of `source`: `Width _GT_`, `5_GT_`, `5 IN_GT_`, `Width _GT_5_GT_`. In `Cost_GT_`,
/// `Cost_GT_5_GT_` and `Sheet.5_GT_` the letters are the end of a name.
pub fn follows_underscored_operator(source: &str, at: usize) -> bool {
    let Some(text) = source.get(..at).filter(|text| ends_underscored_operator(text.as_bytes(), at)) else { return false };
    let from = text.char_indices().rev().take(MAX_LOOK_BACK).last().map_or(0, |(at, _)| at);
    let mut near = text.get(from..).unwrap_or_default();
    // Back over the numbers and the operators that stand together, to what comes before the first of them.
    while ends_underscored_operator(near.as_bytes(), near.len()) {
        let mut before = near.get(..near.len().saturating_sub(OPERATOR_BYTES)).unwrap_or_default();
        if before.ends_with(|c: char| is_name_char(c) || c == '.') {
            let Some(head) = before_number(before) else { return false };
            before = head;
        }
        if !before.ends_with(is_name_char) {
            // A text cut in the middle of what is looked at says nothing of how that begins.
            return from == 0 || !before.is_empty();
        }
        near = before;
    }
    false
}

/// What stands before the number that ends `text`, with its unit if it has one (`5`, `1.5`, `12.5USD`, `5 IN`, `5 HA.`, `5 SQ. IN`). `None` where a name or a path ends.
fn before_number(text: &str) -> Option<&str> {
    let (mut head, mut word) = last_word(text)?;
    if !starts_with_digit(word) {
        // The word is no number: it is a unit when a number stands before it, with white space between them.
        (head, word) = word_before(head)?;
        if word.eq_ignore_ascii_case("SQ") {
            (head, word) = word_before(head)?;
        }
    }
    if starts_with_digit(word) { before_whole_part(head) } else { None }
}

/// The letters and digits at the end of `text`, a point after them left out, and what stands before them.
fn last_word(text: &str) -> Option<(&str, &str)> {
    let end = text.strip_suffix('.').unwrap_or(text);
    end.split_at_checked(end.trim_end_matches(char::is_alphanumeric).len()).filter(|(_, word)| !word.is_empty())
}

/// [`last_word`] of what stands before the white space at the end of `head`; `None` when none is there.
fn word_before(head: &str) -> Option<(&str, &str)> {
    let text = head.trim_end();
    if text.len() == head.len() { None } else { last_word(text) }
}

fn starts_with_digit(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_digit())
}

/// What stands before a number, from what stands before its last digits: the digits before a point are the number's own. `None` where the digits are the last name of a path (`Sheet.5`,
/// `Door.7.5`).
fn before_whole_part(head: &str) -> Option<&str> {
    let Some(whole) = head.strip_suffix('.') else { return Some(head) };
    let before = whole.trim_end_matches(|c: char| c.is_ascii_digit());
    (!before.ends_with(|c: char| c.is_alphanumeric() || matches!(c, '.' | ']' | '\''))).then_some(before)
}
