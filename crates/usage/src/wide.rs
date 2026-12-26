//! Characters that take two columns, between which a line may be broken where no blank stands.

use unicode_width::UnicodeWidthChar;

/// The marks no line ends with.
const OPENING: &str = "（［｛〔〈《「『【〖〘〚";

/// The marks no line begins with: the closing ones, and the small kana and the long vowel mark, which go with the character before them.
const CLOSING: &str = "、。，．：；？！）］｝〕〉》」』】〗〙〛・ーぁぃぅぇぉっゃゅょゎァィゥェォッャュョヮ々ゝゞ";

/// Whether `c` takes two columns: a Chinese character, a kana, a full-width mark.
pub(crate) fn is_wide(c: char) -> bool {
    c.width() == Some(2)
}

/// Whether a line may be broken between `before` and `after`: both wide, `before` no opening mark and `after` no closing one.
pub(crate) fn may_break(before: char, after: char) -> bool {
    is_wide(before) && is_wide(after) && !OPENING.contains(before) && !CLOSING.contains(after)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/usage/src/wide/tests.rs"]
mod tests;
