//! How wide a title or a description is in the result of a search: a full-width character counts two.

/// The widest title a result of a search shows whole.
pub const TITLE_WIDTH: usize = 60;

/// The widths of a description a result of a search shows whole.
pub const DESCRIPTION_WIDTHS: (usize, usize) = (140, 160);

/// The ranges of the characters that take two columns: the East Asian wide and full-width forms of Unicode.
const WIDE: [(u32, u32); 13] = [
    (0x1100, 0x115F),
    (0x2E80, 0x303E),
    (0x3041, 0x33FF),
    (0x3400, 0x4DBF),
    (0x4E00, 0x9FFF),
    (0xA000, 0xA4CF),
    (0xAC00, 0xD7A3),
    (0xF900, 0xFAFF),
    (0xFE30, 0xFE4F),
    (0xFF00, 0xFF60),
    (0xFFE0, 0xFFE6),
    (0x20000, 0x2FFFD),
    (0x30000, 0x3FFFD),
];

/// The width of `text`: one for each character, two for a full-width one.
pub fn width_units(text: &str) -> usize {
    text.chars().map(|c| if WIDE.iter().any(|&(from, to)| (from..=to).contains(&u32::from(c))) { 2 } else { 1 }).sum()
}

#[cfg(test)]
#[path = "../../../../unit-tests/xtask/src/code/i18n/width/tests.rs"]
mod tests;
