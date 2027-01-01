//! The words a process report shows of its own, in English or in the texts a caller gives by key.

mod kinds;
mod label;

pub use label::Label;

pub(super) use kinds::{kind, kind_with_marks};

use std::collections::BTreeMap;

use serde_json::Value;

use crate::draw::Problem;

/// The most characters of a text given for a word.
const MAX_CHARS: usize = 200;

/// The most characters of a key that a refusal repeats.
const MAX_SAID_CHARS: usize = 100;

/// The place of the other text in a pattern.
const PLACE: &str = "{}";

/// The report's own words: English, but for those a caller gave.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Words {
    given: BTreeMap<Label, String>,
}

impl Words {
    /// The words with the texts of the object `texts` by key, of at most 200 characters each; English for a word without one, and for a blank text. A key that is not known, a text that
    /// is too long or no text, and a pattern without its `{}` are refused in words.
    pub fn with(texts: &Value) -> Result<Words, Problem> {
        let texts = texts.as_object().ok_or_else(|| Problem::bad("The words of a process document are an object of texts by key."))?;
        let mut given = BTreeMap::new();
        for (key, text) in texts {
            let Some(label) = Label::ALL.iter().copied().find(|label| label.key() == key) else {
                let said: String = key.chars().take(MAX_SAID_CHARS).collect();
                return Err(Problem::bad(format!("A process document has no word \"{said}\".")));
            };
            let text = text.as_str().filter(|text| text.chars().nth(MAX_CHARS).is_none());
            let text = text.ok_or_else(|| Problem::bad(format!("The word \"{key}\" takes a text of at most {MAX_CHARS} characters.")))?;
            if text.trim().is_empty() {
                continue;
            }
            if label.english().contains(PLACE) && !text.contains(PLACE) {
                return Err(Problem::bad(format!("The word \"{key}\" takes a text with {PLACE} in it, as in \"{}\".", label.english())));
            }
            given.insert(label, text.to_owned());
        }
        Ok(Words { given })
    }

    /// Every word's key and its English, for a caller that gives others.
    pub fn keys() -> impl Iterator<Item = (&'static str, &'static str)> {
        Label::ALL.iter().map(|label| (label.key(), label.english()))
    }

    /// The text of the word `label`.
    pub fn of(&self, label: Label) -> &str {
        self.given.get(&label).map_or(label.english(), String::as_str)
    }

    /// The pattern `label` with `text` in its place.
    pub(super) fn filled(&self, label: Label, text: &str) -> String {
        self.of(label).replacen(PLACE, text, 1)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/process_doc/words/tests.rs"]
mod tests;
