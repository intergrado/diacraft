//! The options of a search: which characters it takes as the same, and where a match may stand.

/// The Options boxes of the Find and Replace dialogs. All are clear when left out, so a search that names none takes the two widths of a character, and
/// Hiragana and Katakana, as the same.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// A character is not its lower or upper case.
    pub match_case: bool,
    /// A full-width and a half-width form of a character are not the same.
    pub match_width: bool,
    /// Hiragana and Katakana are not the same.
    pub match_kana: bool,
    /// A match does not touch a letter, a digit or an underscore on either side.
    pub whole_words: bool,
}
