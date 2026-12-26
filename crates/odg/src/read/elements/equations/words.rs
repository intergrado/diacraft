//! Where the words of a path, of a formula and of a list of places end. The reader splits a path here, and the writer finds the names of a text here, so that both see the
//! same words.

use super::{is_word, number_end};

/// How many bytes the word is long that `text` starts with: a number, the name of an equation with its `?`, an identifier, or one other character. 0 for no text.
pub(crate) fn word_length(text: &str) -> usize {
    let bytes = text.as_bytes();
    let run = |from: usize| bytes.get(from..).map_or(0, |rest| rest.iter().take_while(|b| is_word(**b)).count());
    match text.chars().next() {
        Some('?') => run(1).saturating_add(1),
        Some('0'..='9' | '.') => number_end(bytes, 0),
        Some(first) => run(0).max(first.len_utf8()),
        None => 0,
    }
}

/// Whether the word that `text` starts with is a number.
pub(crate) fn starts_with_number(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_digit() || c == '.')
}

/// How many bytes the parameter is long that `piece`, a part of a path with no blank in it, starts with. **It ends at a command that stands against the number before it** (`0L`): no number and no
/// formula goes on with a capital letter there. The name of an equation holds capital letters of its own (`?f1L`).
pub(crate) fn parameter_length(piece: &str) -> usize {
    let mut length = 0usize;
    while let Some(rest) = piece.get(length..).filter(|rest| !rest.is_empty()) {
        length = length.saturating_add(word_length(rest));
        let is_command_next = || piece.get(length..).is_some_and(|after| after.starts_with(|c: char| c.is_ascii_uppercase()));
        if starts_with_number(rest) && is_command_next() {
            break;
        }
    }
    length
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/elements/equations/words/tests.rs"]
mod tests;
