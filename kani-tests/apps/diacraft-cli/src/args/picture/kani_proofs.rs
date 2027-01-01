//! Kani proofs of the choices of a picture that the command line reads: `--quality`, the colors, an `ID` of `--shapes` and `--size`. No text makes them panic, each value that comes back is in its range, and a
//! text is taken exactly when it is written as the option asks.
//!
//! **Bounds.** Every text, any characters among them, of so few bytes that each place of the form is met once: a number just under, on and past its limit, an `x`, a unit of two letters. A
//! longer text only repeats digits, which the readers of numbers take one after another.
//!
//! **Not proved here:** what a text of digits and dots is as a number (the standard library's `f64`, which has a stand-in), how a list of shapes is cut at its commas and how many it may have, and the words of a refusal: ordinary tests hold
//! them.

use std::num::ParseFloatError;

use super::{color, quality, shape_id, sides};

/// The whole number that `raw` is written as in decimal: digits alone, and one at the least. For at most 19 bytes.
fn whole(raw: &[u8]) -> Option<u64> {
    let mut n = 0_u64;
    for byte in raw {
        if !byte.is_ascii_digit() {
            return None;
        }
        n = n * 10 + u64::from(byte - b'0');
    }
    (!raw.is_empty()).then_some(n)
}

/// `quality` of **every** text of `N` bytes: a whole number from 0 to 100 as it is written, and nothing else. → what it gave.
fn quality_law<const N: usize>() -> Option<u8> {
    let raw: [u8; N] = kani::any();
    let Ok(text) = std::str::from_utf8(&raw) else { return None };
    let got = quality(text).ok();
    assert!(got.map(u64::from) == whole(&raw).filter(|n| *n <= 100));
    got
}

/// Three bytes hold the limit and the numbers past it.
#[kani::proof]
#[kani::unwind(8)]
fn the_quality_of_a_picture_is_a_whole_number_from_0_to_100_or_refused() {
    assert!(quality_law::<0>().is_none());
    let (one, two, three) = (quality_law::<1>(), quality_law::<2>(), quality_law::<3>());
    kani::cover!(one == Some(0), "the least");
    kani::cover!(two == Some(99), "two digits");
    kani::cover!(three == Some(100), "the most");
    kani::cover!(three.is_none(), "a refusal");
}

/// In place of the words of a refusal, which are made with `format!`.
#[expect(dead_code, reason = "the stub's stand-in for `format!`: only `kani::stub` names it")]
fn no_words(_: std::fmt::Arguments<'_>) -> String {
    String::new()
}

/// `color` of **every** text of `N` bytes: the text as it is when it is `#` and six hexadecimal digits, and a refusal for any other. → whether it was taken.
fn color_law<const N: usize>() -> bool {
    let raw: [u8; N] = kani::any();
    // The text of the bytes, and not a borrowed one copied: a text that is one of two copied into a `String` is not the text under Kani 0.68.
    let Ok(text) = String::from_utf8(raw.to_vec()) else { return false };
    let due = N == 7 && raw[0] == b'#' && raw[1..].iter().all(u8::is_ascii_hexdigit);
    let got = color("background", text);
    assert!(got.is_ok() == due);
    if let Ok(kept) = &got {
        assert!(kept.len() == N);
        for (at, byte) in raw.iter().enumerate() {
            assert!(kept.as_bytes().get(at) == Some(byte));
        }
    }
    got.is_ok()
}

/// Seven bytes, the length of a color, and one more and one less.
#[kani::proof]
#[kani::unwind(10)]
#[kani::stub(std::fmt::format, no_words)]
fn a_color_of_a_picture_is_a_hash_and_six_hexadecimal_digits_or_refused() {
    let taken = color_law::<7>();
    kani::cover!(taken, "a color");
    kani::cover!(!taken, "a refusal");
}

#[kani::proof]
#[kani::unwind(10)]
#[kani::stub(std::fmt::format, no_words)]
fn a_text_as_long_as_no_color_is_refused() {
    assert!(!color_law::<1>());
    assert!(!color_law::<6>());
    assert!(!color_law::<8>());
}

/// `shape_id` of **every** text of `N` bytes: the whole number that it is written as, and nothing else: no sign, no blank and no text of no digits. → what it gave.
fn shape_id_law<const N: usize>() -> Option<u32> {
    let raw: [u8; N] = kani::any();
    let Ok(text) = std::str::from_utf8(&raw) else { return None };
    let got = shape_id(text);
    assert!(got.map(u64::from) == whole(&raw));
    got
}

/// Two bytes hold a digit, two and a digit beside anything else.
#[kani::proof]
#[kani::unwind(8)]
fn the_id_of_a_shape_is_a_whole_number_or_refused() {
    assert!(shape_id_law::<0>().is_none());
    let (one, two) = (shape_id_law::<1>(), shape_id_law::<2>());
    kani::cover!(one == Some(0), "the least");
    kani::cover!(two == Some(99), "two digits");
    kani::cover!(two.is_none(), "a refusal");
}

/// The ten digits of the largest `ID` with **any** three at their end: the number up to 4,294,967,295, and a refusal past it, never a number that went round.
#[kani::proof]
#[kani::unwind(12)]
fn a_shape_past_the_largest_id_is_refused_and_does_not_go_round() {
    let mut raw = *b"4294967000";
    let last: [u8; 3] = kani::any();
    // Digits alone: the proof of a short text has every other byte.
    kani::assume(last.iter().all(u8::is_ascii_digit));
    raw[7..].copy_from_slice(&last);
    let Ok(text) = std::str::from_utf8(&raw) else { return };
    let got = shape_id(text);
    let due = 4_294_967_000 + whole(&last).unwrap_or(0);
    assert!(got.map(u64::from) == Some(due).filter(|id| *id <= u64::from(u32::MAX)));
    kani::cover!(got == Some(u32::MAX), "the largest");
    kani::cover!(due == u64::from(u32::MAX) + 1, "one past it");
}

/// What a text of digits and dots is as a number: **any** number, an infinity and one that is none among them, or a refusal. So what is proved holds whatever the standard library reads.
#[expect(dead_code, reason = "the stand-in for the reader of an `f64`: only `kani::stub` names it")]
fn any_number(_: &str) -> Result<f64, ParseFloatError> {
    if kani::any() { Ok(kani::any()) } else { refusal() }
}

/// Every text is a number: what is refused then is refused for its form.
#[expect(dead_code, reason = "the stand-in for the reader of an `f64`: only `kani::stub` names it")]
fn a_number_for_every_text(_: &str) -> Result<f64, ParseFloatError> {
    Ok(2.5)
}

/// What the standard library says of a text that is no number.
fn refusal() -> Result<f64, ParseFloatError> {
    "".parse::<f32>().map(f64::from)
}

/// `sides` of **every** text of five bytes (`1x2in`), whatever its digits are read as: each side that comes back is a number above 0 and no infinity.
#[kani::proof]
#[kani::unwind(8)]
#[kani::stub(<f64 as std::str::FromStr>::from_str, any_number)]
fn the_sides_of_a_picture_are_numbers_above_0() {
    let raw: [u8; 5] = kani::any();
    let Ok(text) = std::str::from_utf8(&raw) else { return };
    let got = sides(text);
    if let Some((width, height, _)) = got {
        assert!(width.is_finite() && width > 0.0 && height.is_finite() && height > 0.0);
    }
    kani::cover!(got.is_some(), "a size");
    kani::cover!(got.is_none(), "a refusal");
}

/// Where the sides of `raw` end and the unit, by the law's own reading: digits and dots, the first `x` or `X`, digits and dots, and a unit or none (pixels).
fn is_a_size(raw: &[u8; 5]) -> Option<&'static str> {
    let (sides, unit) = match raw {
        [.., b'p', b'x'] => (3, "px"),
        [.., b'i', b'n'] => (3, "in"),
        [.., b'c', b'm'] => (3, "cm"),
        _ => (5, "px"),
    };
    let mut crosses = 0;
    for byte in &raw[..sides] {
        match byte {
            b'x' | b'X' => crosses += 1,
            b'0'..=b'9' | b'.' => {}
            _ => return None,
        }
    }
    (crosses == 1).then_some(unit)
}

/// `sides` of **every** text of five bytes, were every text of digits and dots a number: it takes exactly two sides with one `x` between them, in pixels unless a unit stands behind them.
#[kani::proof]
#[kani::unwind(8)]
#[kani::stub(<f64 as std::str::FromStr>::from_str, a_number_for_every_text)]
fn a_size_is_two_sides_with_an_x_between_them_and_a_unit_or_pixels() {
    let raw: [u8; 5] = kani::any();
    let Ok(text) = std::str::from_utf8(&raw) else { return };
    let got = sides(text);
    let due = is_a_size(&raw);
    assert!(got.is_some() == due.is_some());
    if let (Some((width, height, unit)), Some(due)) = (got, due) {
        assert!(width == 2.5 && height == 2.5 && unit == due);
    }
    kani::cover!(got.is_some_and(|(_, _, unit)| unit.as_bytes()[0] == b'c'), "a size in cm");
    kani::cover!(got.is_some() & (raw[4] == b'9'), "a size with no unit");
    kani::cover!(got.is_none() & (raw[1] == b'x') & (raw[3] == b'X'), "two crosses");
}
