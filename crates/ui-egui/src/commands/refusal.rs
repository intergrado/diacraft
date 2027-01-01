//! What a person reads of a refusal: the reason, without the name of the command, or of the step of a batch, that gave it, in the display language where the list of translations
//! has it. A program reads the error whole and in English (`docs/commands/README.md`), so these words are for the window only.
//!
//! A refusal may name a command for a program, between brackets (`Undo the change (edit.undo) to save`). A person knows Undo, not `edit.undo`, so the name is taken out of
//! every reason as it is looked up ([`as_read`], which the window gives to `diacraft_i18n::set_reason_tidy`), after the translation: the list of sentences
//! keeps its English keys, names and all.

use std::borrow::Cow;

use diacraft_engine::{EngineError, find_command};
use diacraft_i18n::reason;

use crate::window::i18n::numbers::with_regional_lengths;
use crate::window::sentence::{capitalised, ended, reason_joined};

/// The most names taken from the front of a reason: a step of a batch and its command, twice over. A program's words are hostile, so the loop has an end.
const MOST_NAMES: usize = 4;

/// The most letters of the ending of a file's name, as `diacraft` has.
const MOST_ENDING: usize = 8;

/// The marks that open a name in quotes or backticks, which stands as it is written.
const QUOTES: [char; 5] = ['"', '\'', '`', '\u{201c}', '\u{2018}'];

/// The pairs of brackets a sentence puts a name between: the Latin writing's, and those of Chinese and Japanese.
const BRACKETS: [(char, char); 2] = [('(', ')'), ('\u{ff08}', '\u{ff09}')];

/// The marks that part a name from the words before it inside brackets.
const PARTINGS: [char; 5] = [':', ',', '\u{ff1a}', '\u{ff0c}', '\u{3001}'];

/// What a person reads of a pair of brackets.
enum Bracket<'a> {
    /// The brackets and what they hold: they name no command.
    Stays,
    /// The brackets, holding only these words.
    Holds(&'a str),
    /// Nothing.
    Goes,
}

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

/// A reason as a person reads it: without the names of commands ([`without_command_names`]), and with the decimal mark of the person's region on a number before a unit. A
/// program is given the reason itself.
pub(crate) fn as_read(words: &str) -> Cow<'_, str> {
    match without_command_names(words) {
        Cow::Borrowed(words) => with_regional_lengths(words),
        Cow::Owned(words) => Cow::Owned(with_regional_lengths(&words).into_owned()),
    }
}

/// `words` without the names of commands that stand between brackets. Brackets that hold only a name go, with the blank before them. Where the name ends them after a colon
/// or a comma, as in `(No Data Graphic, data_graphic.remove)`, the words before stay. Other brackets that name a command, as `(see stencil.list)` does, go whole, and those
/// that name none stay. Only a name of a command of the program is taken for one.
fn without_command_names(words: &str) -> Cow<'_, str> {
    let opens = |c: char| BRACKETS.iter().any(|(open, _)| *open == c);
    let mut out = String::new();
    let mut rest = words;
    let mut changed = false;
    while let Some((before, open, close, after)) = next_bracket(rest) {
        // The end of the brackets, or the opening of one inside them, which is looked at in its turn.
        let Some(end) = after.find(|c| c == close || opens(c)) else { break };
        let Some((inside, tail)) = after.split_at_checked(end) else { break };
        out.push_str(before);
        let Some(left) = tail.strip_prefix(close) else {
            out.push(open);
            out.push_str(inside);
            rest = tail;
            continue;
        };
        match judged(inside) {
            Bracket::Stays => {
                out.push(open);
                out.push_str(inside);
                out.push(close);
            }
            Bracket::Holds(lead) => {
                out.push(open);
                out.push_str(lead);
                out.push(close);
                changed = true;
            }
            Bracket::Goes => {
                out.truncate(out.trim_end_matches(' ').len());
                changed = true;
            }
        }
        rest = left;
    }
    if !changed {
        return Cow::Borrowed(words);
    }
    out.push_str(rest);
    Cow::Owned(out.trim_start().to_owned())
}

/// The first bracket of `words`: what stands before it, the bracket, the one that closes it and what follows.
fn next_bracket(words: &str) -> Option<(&str, char, char, &str)> {
    let (at, open, close) =
        words.char_indices().find_map(|(at, c)| BRACKETS.iter().find(|(open, _)| *open == c).map(|(open, close)| (at, *open, *close)))?;
    let (before, from) = words.split_at_checked(at)?;
    Some((before, open, close, from.strip_prefix(open)?))
}

/// What a person reads of brackets that hold `inside`.
fn judged(inside: &str) -> Bracket<'_> {
    if !names_a_command(inside) {
        return Bracket::Stays;
    }
    words_before_name(inside).map_or(Bracket::Goes, Bracket::Holds)
}

/// The words of `inside` before the name that ends it after a colon or a comma, with at most one word before the name there, as `or` in `, or data_graphic.apply`; where
/// the words kept name no command.
fn words_before_name(inside: &str) -> Option<&str> {
    let (at, mark) = inside.char_indices().rev().find(|(_, c)| PARTINGS.contains(c))?;
    let lead = inside.get(..at)?.trim_end();
    let mut tail = inside.get(at + mark.len_utf8()..)?.split_whitespace();
    let name = tail.next_back()?.trim_matches('`');
    let more = tail.nth(1).is_some();
    (!lead.is_empty() && !more && !names_a_command(lead) && is_command(name)).then_some(lead)
}

/// Whether a word of `words` is the name of a command.
fn names_a_command(words: &str) -> bool {
    words.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.')).any(|word| is_command(word.trim_end_matches('.')))
}

/// Whether `word` is the name of a command, the engine's or the window's.
fn is_command(word: &str) -> bool {
    word.contains('.') && (find_command(word).is_some() || super::ui_commands().any(|c| c.id == word))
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
