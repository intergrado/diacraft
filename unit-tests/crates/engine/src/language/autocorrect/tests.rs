use super::*;

/// `(base, before, after)` of the paragraph of the character before `caret`.
fn split(text: &str, caret: usize) -> Option<(usize, &str, &str)> {
    paragraph_at(text, caret).map(|p| (p.base, p.before, p.after))
}

#[test]
fn only_the_paragraph_of_the_typed_character_is_read() {
    assert_eq!(split("ab\ncd ef\ngh", 6), Some((3, "cd ", "ef")));
    assert_eq!(split("ab\ncd ef\ngh", 11), Some((9, "gh", "")));
    assert_eq!(split("é x", 3), Some((0, "é x", "")));
}

#[test]
fn a_line_end_typed_ends_its_paragraph() {
    assert_eq!(split("ab\ncd", 3), Some((0, "ab\n", "")));
}

#[test]
fn a_caret_before_the_first_character_or_past_the_last_has_no_paragraph() {
    assert_eq!(split("ab", 0), None);
    assert_eq!(split("ab", 3), None);
    assert_eq!(split("", 1), None);
}
