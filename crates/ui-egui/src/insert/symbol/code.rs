//! The box **Character code**: a code is read by hand, and a code that goes nowhere is refused in words.

use diacraft_i18n::tl;

/// The most characters a code may have: eight hexadecimal digits.
const MAX_DIGITS: usize = 8;

/// The first and the last of the code points that are halves of a pair and are no character.
const HALVES: std::ops::RangeInclusive<u32> = 0xD800..=0xDFFF;

/// Why a code goes nowhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    /// The box does not hold hexadecimal digits.
    NoNumber,
    /// The number is past the last code point.
    PastLast(u32),
    /// The number is one half of a surrogate pair.
    HalfPair(u32),
    /// The font has no glyph for the character.
    NotInFont(char),
    /// The font has the character and draws nothing for it: a control, a space, a mark that shows nothing.
    NothingToShow(char),
}

impl Refusal {
    /// The refusal as the dialog says it; `font` is the family shown.
    pub(super) fn words(self, font: &str) -> String {
        match self {
            Refusal::NoNumber => tl!("That is no character code: use hexadecimal digits, such as 00A9").to_owned(),
            Refusal::PastLast(code) => tl!("U+{code} is past the last character, U+10FFFF").replace("{code}", &hex(code)),
            Refusal::HalfPair(code) => tl!("U+{code} is half of a surrogate pair, not a character").replace("{code}", &hex(code)),
            Refusal::NotInFont(c) => tl!("U+{code} is not in {font}").replace("{code}", &hex(u32::from(c))).replace("{font}", font),
            Refusal::NothingToShow(c) => tl!("U+{code} has nothing to show").replace("{code}", &hex(u32::from(c))),
        }
    }
}

/// A code point as the dialog writes it: at least four hexadecimal digits, upper case.
pub(super) fn hex(code: u32) -> String {
    format!("{code:04X}")
}

/// The character `text` names: hexadecimal, with or without `U+`, in either case, spaces around it aside.
pub(super) fn read_code(text: &str) -> Result<char, Refusal> {
    let text = text.trim();
    let digits = text.strip_prefix("U+").or_else(|| text.strip_prefix("u+")).unwrap_or(text);
    if digits.is_empty() || digits.len() > MAX_DIGITS || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Refusal::NoNumber);
    }
    let code = u32::from_str_radix(digits, 16).map_err(|_| Refusal::NoNumber)?;
    if HALVES.contains(&code) {
        return Err(Refusal::HalfPair(code));
    }
    char::from_u32(code).ok_or(Refusal::PastLast(code))
}
