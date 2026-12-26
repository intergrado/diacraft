//! What a person reads of a refusal: the reason, without the name of the command, or of the step of a batch, that gave it, in the display language where the list of translations
//! has it. A program reads the error whole and in English (`docs/commands/README.md`), so these words are for the window only.

use diacraft_engine::EngineError;
use diacraft_i18n::reason;

use crate::window::sentence::{capitalised, ended, reason_joined};

/// The most names taken from the front of a reason: a step of a batch and its command, twice over. A program's words are hostile, so the loop has an end.
const MOST_NAMES: usize = 4;

/// The most letters of the ending of a file's name, as `diacraft` has.
const MOST_ENDING: usize = 8;

/// The marks that open a name in quotes or backticks, which stands as it is written.
const QUOTES: [char; 5] = ['"', '\'', '`', '\u{201c}', '\u{2018}'];

/// `error` as a person reads it: its reason as a sentence, with a capital letter first and a full stop at the end.
pub(crate) fn refusal_words(error: &EngineError) -> String {
    sentence_of(&refusal_reason(error))
}

/// [`refusal_words`] in English: for words that a person and a program are both answered with, which the window looks up where it shows them.
pub(crate) fn english_words(error: &EngineError) -> String {
    sentence_of(&english_reason(error))
}

/// The reason of `error` with no name in front of it, in the display language: for a sentence that holds it.
pub(crate) fn refusal_reason(error: &EngineError) -> String {
    reason_joined(&english_reason(error), "; ")
}

/// The reason of `error` with no name in front of it, as the engine wrote it: for what reads the words or answers a program with them. An error that has no reason once
/// the names are gone gives all its words, so that nothing is ever silent.
pub(crate) fn english_reason(error: &EngineError) -> String {
    let said = error.reason();
    let words = without_names(&said);
    if words.trim().is_empty() { error.to_string() } else { words.to_owned() }
}

/// The words of a refusal already made into text, as a program is answered with them: read here for a person.
pub(crate) fn said_words(said: &str) -> String {
    let words = without_names(said);
    sentence_of(&reason(if words.trim().is_empty() { said } else { words }))
}

/// `words` as a sentence.
fn sentence_of(words: &str) -> String {
    let text = words.trim();
    ended(if text.starts_with(QUOTES) || begins_with_a_file(text) { text.to_owned() } else { capitalised(text) })
}

/// Whether `reason` tells of a file by its name first, as `list.xlsx: there is no such file` does: a name keeps the letters the file has.
fn begins_with_a_file(reason: &str) -> bool {
    let Some((name, ending)) = reason.split_once(": ").and_then(|(name, _)| name.rsplit_once('.')) else { return false };
    !name.is_empty()
        && !name.ends_with(char::is_whitespace)
        && (1..=MOST_ENDING).contains(&ending.len())
        && ending.chars().all(|c| c.is_ascii_alphanumeric())
}

/// `said` without the names at its front, for a sentence that holds a refusal a command answered as text. A reason that holds ` failed: ` further on
/// keeps it.
pub(crate) fn without_names(mut said: &str) -> &str {
    for _ in 0..MOST_NAMES {
        let Some(rest) = after_name(said) else { break };
        said = rest;
    }
    said
}

/// What follows the one name that `said` begins with, as `EngineError` and `command.batch` write names.
fn after_name(said: &str) -> Option<&str> {
    if let Some(step) = said.strip_prefix("batch step ") {
        let named = step.trim_start_matches(|c: char| c.is_ascii_digit()).strip_prefix(" (`")?;
        return named.split_once("`) failed: ").map(|(_, rest)| rest);
    }
    if let Some(rest) = said.strip_prefix("invalid parameters for ") {
        return after_command(rest, &[": "]);
    }
    if let Some(rest) = said.strip_prefix("command ") {
        return after_command(rest, &[" is not available right now: "]);
    }
    after_command(said, &[" failed: ", " failed (not_loaded): ", " failed (stencil_unavailable): "])
}

/// What follows a command's id in backticks and one of `tails`, where `said` begins with them. `layer.apply` writes the same of a step, with the list and
/// the place in it: "`set` entry 0 failed: ".
fn after_command<'a>(said: &'a str, tails: &[&str]) -> Option<&'a str> {
    let (id, rest) = said.strip_prefix('`')?.split_once('`')?;
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_') {
        return None;
    }
    let rest = rest.strip_prefix(" entry ").map_or(rest, |place| place.trim_start_matches(|c: char| c.is_ascii_digit()));
    tails.iter().find_map(|tail| rest.strip_prefix(tail))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/commands/refusal/tests.rs"]
mod tests;
