//! Which characters go on a word of Latin letters, and whether a word stands in a text.

/// Whether `c`, beside a word of Latin letters, is part of it: a letter or a digit of ASCII, a letter with a case, such as `é`, or a mark that stands on a letter. A sign of punctuation and a character of
/// a script without cases (kana, Han) end the word.
pub fn continues_a_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || !c.is_ascii() && (c.is_lowercase() || c.is_uppercase() || matches!(c, '\u{300}'..='\u{36f}'))
}

/// Whether `term` occurs in `lower` (already in lower case) as a whole word: nothing beside it that goes on a word ([`continues_a_word`]), and a name that holds a dot (`draw.io`) is one word, so the extension `drawio`
/// and a word that only ends the same way (`withdraw.io`) are not it. The site's check ([`crate`]'s `site` module) judges its files by this too.
pub fn has_word(lower: &str, term: &str) -> bool {
    lower.match_indices(term).any(|(i, _)| {
        let before = lower.get(..i).and_then(|left| left.chars().next_back());
        let after = lower.get(i + term.len()..).and_then(|right| right.chars().next());
        !before.is_some_and(continues_a_word) && !after.is_some_and(continues_a_word)
    })
}
