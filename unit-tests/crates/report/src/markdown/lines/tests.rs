use proptest::prelude::{ProptestConfig, any, prop_oneof, proptest};
use proptest::strategy::{Just, Strategy};
use proptest::test_runner::FileFailurePersistence;

use super::*;

#[test]
fn every_kind_of_line_end_is_one_line_feed() {
    assert_eq!(with_line_feeds("a\r\nb\rc\nd\n\re"), "a\nb\nc\nd\n\ne");
}

#[test]
fn a_line_with_text_gets_two_blanks_and_a_line_without_gets_none() {
    assert_eq!(marked("a\n\n  \n> b\n>\n> >\nc"), "a  \n\n  \n> b  \n>\n> >\nc  ");
}

#[test]
fn one_backslash_at_the_end_is_a_break_of_its_own_and_two_are_text() {
    assert_eq!(marked("a\\\nb\\\\\nc\\\\\\"), "a\\\nb\\\\  \nc\\\\\\  ");
}

#[test]
fn a_picture_is_marked_unless_its_sign_is_escaped() {
    assert_eq!(marked("![a](b) \\![c](d) \\\\![e](f)"), "\u{fdd0}![a](b) \\![c](d) \\\\\u{fdd0}![e](f)  ");
}

#[test]
fn a_data_address_is_broken_for_the_reader_with_and_without_a_backslash() {
    assert_eq!(marked("(data:x) (data\\:x) database"), "(data\u{fdd1}:x) (data\u{fdd1}\\:x) database  ");
}

#[test]
fn a_comment_that_would_hide_more_than_itself_is_held() {
    assert_eq!(marked("<!-- a --> b\n- <!-- c -->\n<!-- d\ne -->"), "\u{fdd1}<!-- a --> b  \n- <!-- c -->  \n<!-- d  \ne -->  ");
    // The second has no end, so all that follows would be hidden.
    assert_eq!(marked("<!-- a -->\n\n<!-- b\nc"), "<!-- a -->  \n\n\u{fdd1}<!-- b  \nc  ");
}

#[test]
fn the_characters_that_mark_are_no_part_of_a_text() {
    assert_eq!(with_line_feeds("a\u{fdd0}b\u{fdd1}c"), "abc");
}

#[test]
fn a_mark_counts_as_a_picture_only_where_the_reader_took_the_sign() {
    assert_eq!(pictures("\u{fdd0}plan and \u{fdd0}![no picture and \u{fdd0}"), 2);
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))), ..ProptestConfig::default() })]

    #[test]
    fn a_code_line_comes_back_as_it_was(
        line in prop_oneof![
            "[ >\\\\a\t]{0,12}",
            any::<String>().prop_map(|text| text.replace(['\n', '\r'], "")),
            Just("  ".to_owned()),
        ]
    ) {
        let line = with_line_feeds(&line).into_owned();
        let given = marked(&line);
        assert_eq!(unmarked(unpadded(&given)), line);
    }

    #[test]
    fn a_quoted_code_line_comes_back_as_it_was(line in "[ >\\\\a]{0,12}") {
        let given = marked(&format!("> {line}"));
        assert_eq!(unpadded(given.strip_prefix("> ").unwrap()), line);
    }
}
