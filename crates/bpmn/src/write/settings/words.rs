//! The words that stand directly before a colon in a value or a text, any of which may be a prefix.

use diacraft_container::xml::{name_char, name_start_char};

/// The words that stand directly before a colon in `text`, in their order: each run of characters of a name that ends there, from the first that can begin one. What it takes grows with the
/// length of the text alone, for no run goes past the colon before it.
pub(in crate::write) fn before_colons(text: &str) -> impl Iterator<Item = &str> {
    text.match_indices(':').filter_map(|(at, _)| {
        let before = text.get(..at)?;
        let from = before.char_indices().rev().take_while(|(_, c)| *c != ':' && name_char(*c)).last().map(|(from, _)| from)?;
        let word = before.get(from..)?.trim_start_matches(|c: char| !name_start_char(c));
        (!word.is_empty()).then_some(word)
    })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/bpmn/src/write/settings/words/tests.rs"]
mod tests;
