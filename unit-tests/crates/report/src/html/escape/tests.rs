use super::*;

#[test]
fn the_five_markup_characters_are_entities() {
    assert_eq!(escape("a&b<c>d\"e'f"), "a&amp;b&lt;c&gt;d&quot;e&apos;f");
    assert_eq!(escape("&amp;"), "&amp;amp;");
}

#[test]
fn controls_and_the_two_noncharacters_become_spaces_and_tab_and_line_ends_stay() {
    assert_eq!(escape("\t\n\r\u{0}\u{b}\u{7f}\u{9f}\u{fffe}\u{ffff}é"), "\t\n\r      é");
}

#[test]
fn a_language_is_written_only_when_it_is_a_tag() {
    assert_eq!(lang_attr(Some("en-US")), Some("en-US"));
    assert_eq!(lang_attr(Some(" de ")), Some("de"));
    for text in ["", "  ", "1a", "-en", "x\"y", "en US", &"a".repeat(36)] {
        assert_eq!(lang_attr(Some(text)), None, "{text:?}");
    }
    assert_eq!(lang_attr(Some(&"a".repeat(35))), Some(&*"a".repeat(35)));
    assert_eq!(lang_attr(None), None);
}
