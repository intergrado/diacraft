use std::borrow::Cow;

use super::{Decoded, Entity, Written, entity, take_text};
use crate::cursor::Cursor;
use crate::notes::Notes;

pub(super) fn shown(raw: &str) -> String {
    Written::plain(raw).shown("A", &mut Notes::default())
}

fn markdown(raw: &str) -> String {
    Written::unquoted(Cow::Owned(format!("`{raw}`"))).shown("A", &mut Notes::default())
}

#[test]
fn numbers_and_six_names_are_characters() {
    for (raw, text) in [
        ("a double quote:#quot;", "a double quote:\""),
        ("a dec char:#9829;", "a dec char:\u{2665}"),
        ("#35;#38;#lt;#gt;#amp;#apos;", "#&<>&'"),
        ("a#nbsp;", "a\u{a0}"),
        ("#99999999999999999999;", "\u{fffd}"),
        ("#55296;", "\u{fffd}"),
        ("a#0;b", "ab"),
    ] {
        assert_eq!(shown(raw), text, "{raw}");
    }
}

/// And more names: each is its character.
#[test]
fn a_name_of_the_html_standard_is_its_character() {
    for (raw, text) in [("#copy; #check;", "\u{a9} \u{2713}"), ("caf#eacute;", "caf\u{e9}"), ("#star;#lbrack;", "\u{2606}["), ("#COPY;", "\u{a9}")] {
        assert_eq!(shown(raw), text, "{raw}");
    }
}

#[test]
fn a_code_of_two_characters() {
    assert_eq!(shown("a#NotEqualTilde;b"), "a\u{2242}\u{338}b");
    assert_eq!(shown("#fjlig;"), "fj");
}

#[test]
fn the_semicolon_of_a_long_name_ends_no_statement() {
    let mut cursor = Cursor::new("#CounterClockwiseContourIntegral; x; y", 0);
    let text = take_text(&mut cursor, |c| c == ';');
    assert_eq!(text, "#CounterClockwiseContourIntegral; x");
    assert_eq!(cursor.rest(), "; y");
    assert_eq!(shown(text), "\u{2233} x");
}

#[test]
fn a_hash_that_starts_no_code_is_text() {
    for raw in ["#", "#;", "# 35;", "#f9f", "C# is; fine", "#35", "#é;", &format!("#{};", "1".repeat(33))] {
        assert_eq!(entity(raw, raw.find('#').unwrap()), None, "{raw}");
        assert_eq!(shown(raw), raw);
    }
    assert_eq!(entity(&format!("#{};", "0".repeat(32)), 0), Some(Entity { shown: Some(Decoded::one('\0')), length: 34 }));
}

#[test]
fn a_text_ends_at_the_first_end_that_is_in_no_code() {
    for (raw, text) in [
        ("a #amp; b; c", "a #amp; b"),
        ("#35;;", "#35;"),
        ("C# notes; d", "C# notes"),
        ("#; a", "#"),
        ("#é; a", "#é"),
        ("a #copy;", "a #copy;"),
        ("", ""),
        ("; a", ""),
    ] {
        let mut cursor = Cursor::new(raw, 0);
        assert_eq!(take_text(&mut cursor, |c| c == ';'), text, "{raw}");
        assert_eq!(cursor.rest(), &raw[text.len()..], "{raw}");
    }
}

#[test]
fn a_markdown_string_loses_its_marks_and_keeps_its_lines() {
    assert_eq!(markdown("This **is** _Markdown_"), "This is Markdown");
    assert_eq!(markdown("Line1\nLine 2"), "Line1\nLine 2");
    assert_eq!(markdown("***both*** and *a **b** c*"), "both and a b c");
    assert_eq!(shown("2 * 3 and **x**"), "2 * 3 and **x**", "another label keeps them");
    assert_eq!(markdown("caf\u{e9} **\u{e9}t\u{e9}** #9829;"), "caf\u{e9} \u{e9}t\u{e9} \u{2665}");
}

#[test]
fn a_label_holds_no_control_and_nothing_that_turns_text_round() {
    assert_eq!(shown("a\u{1}b\u{202e}c\u{2066}d\te\u{fffe}"), "abcd\te");
    assert_eq!(shown("a#8238;b"), "ab", "by its number too");
}
