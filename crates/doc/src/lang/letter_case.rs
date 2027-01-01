//! Whether a language is written with capital and small letters, by CLDR's likely script of it.

use super::{Tag, likely_script};

/// The scripts with a capital and a small form of each letter that a language's likely script names: Adlam, Armenian, Coptic, Cyrillic, Greek, Latin with its Gaelic
/// form, and Osage. Georgian is not among them: its capitals set whole lines and never begin a word.
const WITH_CASE: [&str; 8] = ["Adlm", "Armn", "Copt", "Cyrl", "Grek", "Latg", "Latn", "Osge"];

/// Whether `tag`'s language is written with capital and small letters. True for a language CLDR gives no likely script, whose own letters then say.
pub fn has_letter_case(tag: &Tag) -> bool {
    likely_script(tag).is_none_or(|script| WITH_CASE.contains(&script))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/doc/src/lang/letter_case/tests.rs"]
mod tests;
