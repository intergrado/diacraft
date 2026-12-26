//! Text from a client, made safe to show, and the marks of the texts that a person reads in their own language.

mod said;

/// `text` for a message, a log line or a window: control, line-separator and direction characters, those that show
/// nothing and a variation selector that does not stand directly after a character that shows escaped, every other
/// character as it is (an apostrophe, a backslash, an accent made of a combining mark, the joiner in an emoji, other
/// scripts), cut at `most` characters of the escaped text with `…` when there was more.
///
/// Ids, keys, paths and method names come from the control channel and MCP, which are hostile, so what they hold
/// never reaches an error as it is. An escape is kept whole or dropped whole, never cut, and a very long text
/// costs only the characters that are shown. A backslash is not escaped, so `\n` in the output can be a newline
/// that was there or the two characters that were. The rule itself is [`diacraft_prefs::shown_chars`], which the
/// settings crate below the engine uses for its own notes.
pub fn shown(text: &str, most: usize) -> String {
    diacraft_prefs::shown_chars(text.chars().inspect(|_| crate::tally::core::text_walked()), most)
}

/// `sentence` with `value` in its `place`, the value cut so that the whole is at most `most` characters. The sentence itself is never cut, so that a catalog can translate it.
pub(crate) fn with_value(sentence: &str, place: &str, value: &str, most: usize) -> String {
    let room = most.saturating_sub(sentence.chars().count().saturating_sub(place.chars().count()));
    sentence.replace(place, &shown(value, room))
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/text/tests.rs"]
mod tests;
