use std::borrow::Cow;

use super::*;

fn decode(text: &str) -> String {
    decoded(Cow::Borrowed(text)).into_owned()
}

#[test]
fn the_control_characters_of_the_old_format_stand_for_what_they_mean() {
    assert_eq!(decode("\u{E009}"), "\t");
    assert_eq!(decode("\u{E00A}"), "\n");
    assert_eq!(decode("\u{E00D}"), "\r");
    for code in (0xE000..=0xE01F).filter(|code| !matches!(code, 0xE009 | 0xE00A | 0xE00D)) {
        let character = char::from_u32(code).unwrap();
        assert_eq!(decode(&character.to_string()), "", "U+{code:04X}");
    }
}

#[test]
fn a_text_without_one_comes_back_borrowed() {
    let text = "plain text";
    let out = decoded(Cow::Borrowed(text));
    assert!(matches!(out, Cow::Borrowed(_)));
    assert_eq!(out, text);
}

#[test]
fn two_in_a_row_and_one_at_each_end_are_each_read() {
    assert_eq!(decode("a\u{E00A}\u{E00D}b"), "a\n\rb");
    assert_eq!(decode("\u{E00A}ab\u{E009}"), "\nab\t");
}

#[test]
fn the_rest_of_the_private_use_area_stays() {
    assert_eq!(decode("a\u{E020}\u{F0B7}b"), "a\u{E020}\u{F0B7}b");
}
