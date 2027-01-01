use super::super::names::NAMES;
use super::super::{decode_html_reference, unescape_html};
use super::{TEXT, named};

/// The records of the table as (name, characters), in the order written.
fn records() -> Vec<(&'static str, &'static str)> {
    TEXT.split_terminator('\0').map(|record| record.split_once(' ').unwrap()).collect()
}

#[test]
fn the_table_has_the_2125_names_of_the_standard_in_byte_order_with_none_twice() {
    let records = records();
    assert_eq!(records.len(), 2_125, "the names of the standard that end in a semicolon");
    for pair in records.windows(2) {
        assert!(pair[0].0.as_bytes() < pair[1].0.as_bytes(), "{pair:?}");
    }
    // The sizes of the two columns of the standard's list: a record lost, doubled or cut shows here.
    assert_eq!(records.iter().map(|(name, _)| name.len()).sum::<usize>(), 14_004);
    assert_eq!(records.iter().map(|(_, characters)| characters.len()).sum::<usize>(), 6_216);
    for (name, characters) in &records {
        assert!(name.bytes().all(|byte| byte.is_ascii_alphanumeric()), "{name}");
        assert!((1..=2).contains(&characters.chars().count()), "{name}: {characters:?}");
    }
    assert_eq!(records.iter().filter(|(_, characters)| characters.chars().count() == 2).count(), 93);
}

#[test]
fn the_search_finds_every_name_of_the_table() {
    let records = records();
    assert_eq!(records.len(), 2_125);
    for (name, characters) in records {
        assert_eq!(named(name), Some(characters), "{name}");
        assert_eq!(decode_html_reference(name).map(|decoded| decoded.into_iter().collect::<String>()).as_deref(), Some(characters), "{name}");
    }
}

#[test]
fn every_name_of_html_401_gives_the_same_character_but_lang_and_rang() {
    let other: Vec<(&str, &str)> = NAMES
        .iter()
        .map(|(name, c)| (*name, *c, named(name).unwrap_or_default()))
        .filter(|(_, c, found)| *found != c.to_string())
        .map(|(name, _, found)| (name, found))
        .collect();
    assert_eq!(other, [("lang", "\u{27e8}"), ("rang", "\u{27e9}")], "a browser's two differ from HTML 4.01's");
}

#[test]
fn a_mark_a_pair_and_the_longest_name_are_read() {
    assert_eq!(named("check"), Some("\u{2713}"));
    assert_eq!(named("NotEqualTilde"), Some("\u{2242}\u{338}"));
    assert_eq!(named("CounterClockwiseContourIntegral"), Some("\u{2233}"));
    assert_eq!(named("NewLine"), Some("\n"));
    assert_eq!(named("Tab"), Some("\t"));
    assert_eq!(records().iter().map(|(name, _)| name.len()).max(), Some(31), "CounterClockwiseContourIntegral is the longest");
    assert_eq!(unescape_html("&CounterClockwiseContourIntegral;"), "\u{2233}", "the look for the semicolon holds it");
}

#[test]
fn another_case_a_longer_name_and_an_empty_one_give_nothing() {
    assert_eq!(named("COPY"), Some("\u{a9}"), "the standard has this one in both cases");
    for name in ["Copy", "copyx", "", "copy;", " copy", "NBSP", "A", "zzzzzzzz", "\u{e9}", "a b"] {
        assert_eq!(named(name), None, "{name:?}");
        assert!(decode_html_reference(name).is_none(), "{name:?}");
    }
}
