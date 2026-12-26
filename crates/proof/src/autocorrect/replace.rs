//! Replace text as you type: the row of the list that ends at the caret becomes its replacement.

use super::characters::{is_letter, is_quote, is_word_char};
use super::draft::Draft;
use super::format_as_typed::is_symbol;
use super::language::Language;
use super::letter_case::{capital, small};
use super::{MAX_TYPED_CHARS, Replacements, Rules};

/// Puts the replacement of the longest row that ends at the character just typed in its place, and says where it starts. The character typed must end the row: it is
/// neither a letter nor a digit.
pub(super) fn replace(draft: &mut Draft, list: &Replacements, rules: &Rules, language: &Language) -> Option<usize> {
    let typed = draft.typed();
    if is_word_char(typed) || is_symbol(typed) {
        return None;
    }
    let end = draft.end();
    // The start of the text comes first, so the longest row is found first.
    let (start, replacement) = (end.saturating_sub(MAX_TYPED_CHARS)..end).find_map(|start| {
        let written = draft.before().get(start..)?;
        let replacement = replacement_of(written, list, rules, language)?;
        stands_alone(draft, start, written).then_some((start, replacement))
    })?;
    let replacement = if rules.smart_quotes { with_apostrophes(&replacement) } else { replacement };
    draft.replace(start..end, &replacement);
    Some(start)
}

/// What the list makes of `written`: the row with the same characters, else, for a word with capitals in it, the row in small letters with the word's capitals.
fn replacement_of(written: &[char], list: &Replacements, rules: &Rules, language: &Language) -> Option<String> {
    let typed: String = written.iter().collect();
    if let Some(replacement) = list.get(&typed) {
        return Some(replacement.to_owned());
    }
    if !written.iter().all(|c| c.is_alphabetic()) || !written.iter().any(|c| c.is_uppercase()) {
        return None;
    }
    let in_small: String = written.iter().map(|c| small(*c, language)).collect();
    list.get(&in_small).map(|replacement| with_capitals_of(written, replacement, rules, language))
}

/// `replacement` with the capitals of the word it replaces: all of them for a word in capitals, the first for a word that begins with one or was typed under Caps Lock. One
/// with capitals of its own keeps them.
fn with_capitals_of(written: &[char], replacement: &str, rules: &Rules, language: &Language) -> String {
    if replacement.chars().any(char::is_uppercase) {
        return replacement.to_owned();
    }
    let capitals = |letters: &[char]| letters.iter().all(|c| c.is_uppercase());
    match written {
        [_, _, ..] if capitals(written) => replacement.chars().map(|c| capital(c, language).unwrap_or(c)).collect(),
        [first, rest @ ..] if first.is_uppercase() || (rules.caps_lock && rest.len() > 1 && capitals(rest)) => {
            let mut letters = replacement.chars();
            letters.next().map(|c| capital(c, language).unwrap_or(c)).into_iter().chain(letters).collect()
        }
        _ => replacement.to_owned(),
    }
}

/// Whether the row `written`, which starts at `start`, stands alone in the text. A row with no letter and no digit may follow a word directly, as `...` does. A single
/// letter is replaced only where it is a word of a sentence: not in `i.e.`, `(i)`, `-i` or `i/o`.
fn stands_alone(draft: &Draft, start: usize, written: &[char]) -> bool {
    if !written.iter().any(|c| c.is_alphanumeric()) {
        return true;
    }
    if !draft.begins_word(start) {
        return false;
    }
    let before = draft.character_before(start);
    let typed = draft.typed();
    written.len() > 1
        || (before.is_none_or(|c| c.is_whitespace() || is_quote(c))
            && (typed.is_whitespace() || is_quote(typed) || matches!(typed, ',' | ';' | ':' | '!' | '?')))
}

/// `text` with a curly apostrophe for each straight one between two letters, as typing the word gives.
fn with_apostrophes(text: &str) -> String {
    let letters: Vec<char> = text.chars().collect();
    let is_word = |at: Option<usize>| at.and_then(|at| letters.get(at)).is_some_and(|c| is_letter(*c));
    let curled = |(at, c): (usize, &char)| if *c == '\'' && is_word(at.checked_sub(1)) && is_word(at.checked_add(1)) { '’' } else { *c };
    letters.iter().enumerate().map(curled).collect()
}
