//! DiaCraft's spelling check, the adapter over craft-proof, and the rules of AutoCorrect (design `2026-11-26-language-proofing-design.md` 7).
//!
//! craft-proof does the spelling (Hunspell pairs, the four SCOWL Englishes, the options of the File menu, suggestions). A Spanish or German run is checked by its own
//! region's dictionary where one is installed. This crate adds what DiaCraft asks of one
//! paragraph: the runs' own languages with nothing checked where a language has no dictionary ready, East Asian letters and words over 64 characters left alone, the
//! person's custom dictionaries and the drawing's Ignore All list, dictionaries loaded on a thread of their own for a window, and dictionaries added from a file.
//! It knows no document model: the engine gives it texts and spans of characters. What is put right as a person types is in [`autocorrect`]. Grammar is not built;
//! [`Kind::Grammar`] keeps its place.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod autocorrect;
pub mod dicts;
pub mod sources;

mod budget;
mod check;
mod english;
mod filters;
mod offsets;

pub use budget::{MAX_DOC_LANGUAGES, MAX_PIECE_BYTES, MAX_SUGGESTIONS, MAX_TEXT_CHARS_CHECKED, MAX_WORD_CHARS, MENU_SUGGESTIONS};
pub use check::{Checked, FIELD_SEPARATOR, Finding, Kind, Options, Span, Unchecked, Words, Work, check_paragraph, suggest};
pub use english::English;
pub use offsets::Offsets;
pub use sources::{Load, Source, Sources, State, Why, dictionary_generation, installed_packs_dir, packs_beside};

use icu_normalizer::ComposingNormalizerBorrowed;

/// The words of `text` as the checker splits it, as byte ranges: what a whole-word search (Change All) matches.
pub fn words(text: &str) -> Vec<(usize, usize)> {
    craft_proof::words(text)
}

/// `text` in its composed form (NFC): an accented letter written as two characters is the one that means it, so two texts that are the same to a reader compare as the same.
pub fn composed(text: &str) -> String {
    ComposingNormalizerBorrowed::new_nfc().normalize(text).into_owned()
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/proof/test_support.rs"]
pub mod test_support;

#[cfg(test)]
#[path = "../../../unit-tests/crates/proof/src/lib/tests.rs"]
mod tests;
