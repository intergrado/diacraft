//! Whether a 64-bit float, which is what a number column keeps, gives back the digits that a file has.

/// The largest whole number up to which every whole number has a float of its own, 2^53, as its digits.
const EVERY_ONE_HELD: &[u8] = b"9007199254740992";

/// The digits of any number, counted from its first to the last that is not a closing zero, that its float always gives back (`f64::DIGITS`).
const ALWAYS_KEPT: usize = 15;

/// Whether `text` is a number in plain digits, an identifier or an account number as a rule, that would not surely come back from a float with the digits it has: its whole part is past
/// 9,007,199,254,740,992, from where two whole numbers can share one float, and it has more than 15 digits before its closing zeros. So `12345678901234567` loses digits, and
/// `10000000000000000` does not. A number with an exponent is a measure and not an identifier, and it loses none here. Neither does a text that is no number.
pub fn loses_digits(text: &str) -> bool {
    let body = unsigned(text);
    let (whole, fraction) = body.split_once('.').unwrap_or((body, ""));
    let (whole, fraction) = (whole.as_bytes(), fraction.as_bytes());
    if !whole.iter().chain(fraction).all(u8::is_ascii_digit) {
        return false;
    }
    let whole = without_leading_zeros(whole);
    is_past_every_one_held(whole) && (fraction.iter().any(|digit| *digit != b'0') || without_closing_zeros(whole).len() > ALWAYS_KEPT)
}

/// `text` without its sign.
pub(crate) fn unsigned(text: &str) -> &str {
    text.strip_prefix(['+', '-']).unwrap_or(text)
}

/// Whether the whole number of these digits, which begin with no zero, is past [`EVERY_ONE_HELD`].
fn is_past_every_one_held(whole: &[u8]) -> bool {
    // Of two numbers with as many digits the larger one is the one whose digits come later.
    whole.len() > EVERY_ONE_HELD.len() || (whole.len() == EVERY_ONE_HELD.len() && whole > EVERY_ONE_HELD)
}

fn without_leading_zeros(mut digits: &[u8]) -> &[u8] {
    while let [b'0', rest @ ..] = digits {
        digits = rest;
    }
    digits
}

fn without_closing_zeros(mut digits: &[u8]) -> &[u8] {
    while let [rest @ .., b'0'] = digits {
        digits = rest;
    }
    digits
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/data/src/digits/tests.rs"]
mod tests;
