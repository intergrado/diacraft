//! Two values of a file that are written otherwise and say the same number: what counts as a whole number, and what its sign and its digits are.
//!
//! **Not proved here:** `Form::says_the_same` as a whole. It passes over the blanks round a value first, and with that search a text of one byte took 600 seconds. Behind it stands the choice that is
//! proved here, and unit tests hold the blanks.

use super::{is_whole, number};

/// Any text of each length up to four bytes: it is a whole number just when it is a sign or none and digits. Then its first digit that counts is not 0, and nought has no digit and no sign, whatever sign it
/// was written with. A length for each harness, because one that is not known makes every loop as long as the longest.
macro_rules! texts_of {
    ($($name:ident: $length:literal;)*) => {$(
        #[kani::proof]
        #[kani::unwind(6)]
        fn $name() {
            let raw: [u8; $length] = kani::any();
            let Ok(text) = std::str::from_utf8(&raw) else { return };
            let value = said(&raw);
            assert!(is_whole(text) == value.is_some());
            let (is_below, digits) = number(text);
            if let Some(value) = value {
                assert!(is_below == (value < 0));
                assert!(digits.is_empty() == (value == 0));
                assert!(digits.is_empty() || digits.as_bytes()[0] != b'0');
            }
            kani::cover!(value == Some(0), "nought");
            kani::cover!(value.is_none(), "no number");
        }
    )*};
}

texts_of! {
    a_text_of_one_byte_is_a_whole_number_or_none: 1;
    a_text_of_two_bytes_is_a_whole_number_or_none: 2;
    a_text_of_three_bytes_is_a_whole_number_or_none: 3;
    a_text_of_four_bytes_is_a_whole_number_or_none: 4;
}

/// The whole number that `text` says, read here a byte at a time: a sign or none, then digits alone. `None` for what is none.
fn said(text: &[u8]) -> Option<i32> {
    let (is_below, digits) = match text.first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    let mut value = 0;
    for byte in digits {
        if *byte < b'0' || *byte > b'9' {
            return None;
        }
        value = value * 10 + i32::from(*byte - b'0');
    }
    (!digits.is_empty()).then_some(if is_below { -value } else { value })
}

/// Any two whole numbers, of three bytes and of two: they have one sign and the same digits just when they are one number, whatever sign and noughts each is written with.
#[kani::proof]
#[kani::unwind(5)]
fn two_texts_have_one_sign_and_the_same_digits_when_they_are_one_number() {
    let (one, other): ([u8; 3], [u8; 2]) = (kani::any(), kani::any());
    let (Some(first), Some(second)) = (said(&one), said(&other)) else { return };
    let (Ok(one), Ok(other)) = (std::str::from_utf8(&one), std::str::from_utf8(&other)) else { panic!("digits are UTF-8") };
    let is_same = number(one) == number(other);
    assert!(is_same == (first == second));
    kani::cover!(is_same & (second == 0) & (one.as_bytes()[0] == b'-'), "nought with a sign");
    kani::cover!(is_same & (one.as_bytes()[0] == b'+'), "a sign that says nothing");
    kani::cover!(!is_same & (first == -second) & (second != 0), "one below nought");
}
