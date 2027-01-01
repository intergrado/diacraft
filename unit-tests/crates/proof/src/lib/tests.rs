//! The composed form of a text.

use super::composed;

#[test]
fn an_accented_letter_of_two_characters_composes_into_one() {
    assert_eq!(composed("Jose\u{301}"), "Jos\u{e9}");
    assert_eq!(composed("Jos\u{e9}"), "Jos\u{e9}", "what is composed already stays");
    assert_eq!(composed("Ana Silva"), "Ana Silva", "letter case and blanks are not touched");
    assert_eq!(composed(""), "");
}
