//! What is left of a script's text in a drawing and in a message.

use super::*;

#[test]
fn a_name_keeps_the_characters_a_drawing_can_show() {
    let of = |text: &str, most| name(text.chars(), most);
    assert_eq!(of("a\u{202e}b\n\u{7f}\u{fffe}c", 9), ("abc".to_owned(), false));
    assert_eq!(of("abc", 3), ("abc".to_owned(), false));
    assert_eq!(of("abcd", 3), ("abc".to_owned(), true));
    assert_eq!(of("abc\u{202e}", 3), ("abc".to_owned(), false), "what is not kept is not cut either");
}

#[test]
fn a_comment_keeps_its_lines_and_is_cut_between_characters() {
    let of = |text: &str, most| comment(text.chars(), most);
    assert_eq!(of("a\r\nb\rc\n\td\u{7}", 99), ("a\nb\nc\n d".to_owned(), false));
    assert_eq!(of("\u{e9}\u{e9}", 3), ("\u{e9}".to_owned(), true));
    assert_eq!(of("\u{e9}\u{e9}", 4), ("\u{e9}\u{e9}".to_owned(), false));
}

#[test]
fn what_is_quoted_is_one_line_of_forty_characters_at_most() {
    assert_eq!(found("  a \r\n\t b\u{202e}  "), "a b");
    assert_eq!(found(&"x".repeat(99)).len(), 40);
    assert_eq!(found(&"x ".repeat(99)), "x ".repeat(20).trim_end());
}
