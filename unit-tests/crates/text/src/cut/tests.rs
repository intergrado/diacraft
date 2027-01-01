//! Unit tests of cutting a text to a number of characters at a boundary a person sees.

use super::cut_to;

#[test]
fn a_short_text_is_kept_and_a_long_one_is_cut_at_the_count() {
    assert_eq!(cut_to("", 31), "");
    assert_eq!(cut_to("abc", 3), "abc");
    assert_eq!(cut_to("abcd", 3), "abc");
    assert_eq!(cut_to("abc", 0), "");
}

#[test]
fn a_character_with_its_marks_goes_whole_or_not_at_all() {
    // A letter and the mark drawn over it are two scalar values and one character a person sees.
    assert_eq!(cut_to("ae\u{301}b", 2), "a");
    assert_eq!(cut_to("ae\u{301}b", 3), "ae\u{301}");
    // A family is one character of seven scalar values.
    let family = "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}";
    assert_eq!(cut_to(&format!("a{family}"), 5), "a");
    assert_eq!(cut_to(&format!("a{family}"), 6), format!("a{family}"));
}
