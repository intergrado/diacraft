//! The encodings of a script, its line ends and its places.

use diacraft_sql::notes::class;
use diacraft_sql::{Encoding, Error, Limits, ReadOptions, Schema, read};

use crate::support::{auto, names, noted, problems};

fn read_bytes(bytes: &[u8], encoding: Option<Encoding>) -> Result<Schema, Error> {
    read(bytes, &ReadOptions { encoding, ..ReadOptions::default() }, &Limits::default())
}

#[test]
fn a_byte_order_mark_says_the_encoding_and_is_no_text() {
    let script = "CREATE TABLE caf\u{e9} (id INT);";
    let little: Vec<u8> = "\u{feff}".chars().chain(script.chars()).collect::<String>().encode_utf16().flat_map(u16::to_le_bytes).collect();
    let big: Vec<u8> = "\u{feff}".chars().chain(script.chars()).collect::<String>().encode_utf16().flat_map(u16::to_be_bytes).collect();
    let eight = format!("\u{feff}{script}").into_bytes();
    for (bytes, encoding) in [(little, Encoding::Utf16), (big, Encoding::Utf16), (eight, Encoding::Utf8)] {
        let schema = read_bytes(&bytes, None).unwrap();
        assert_eq!((names(&schema), schema.encoding), (vec!["caf\u{e9}".to_owned()], encoding));
        assert_eq!(noted(&schema), []);
        assert_eq!(schema.tables[0].line, 1);
    }
}

#[test]
fn bytes_that_are_not_valid_are_counted_with_their_lines() {
    let bytes = [b"\xEF\xBB\xBFCREATE TABLE a (id INT);\r\n-- \xE9\r-- \xFF \xFF\n-- \xC3".as_slice()].concat();
    let schema = read_bytes(&bytes, None).unwrap();
    assert_eq!(schema.encoding, Encoding::Utf8, "the mark says so");
    assert_eq!(noted(&schema), [(class::TEXT_NOT_VALID, 4, vec!["2", "3", "4"])]);
    // Half a pair, and an odd byte at the end.
    let mut units: Vec<u8> = "CREATE TABLE a (id INT); --".encode_utf16().flat_map(u16::to_le_bytes).collect();
    units.extend([0x00, 0xD8, b'x', 0x00, b'y']);
    let schema = read_bytes(&units, Some(Encoding::Utf16)).unwrap();
    assert_eq!(noted(&schema), [(class::TEXT_NOT_VALID, 2, vec!["1"])]);
}

#[test]
fn an_encoding_chosen_is_not_a_guess() {
    let schema = read_bytes(b"CREATE TABLE caf\xE9 (id INT);", Some(Encoding::Windows1252)).unwrap();
    assert_eq!((names(&schema), noted(&schema)), (vec!["caf\u{e9}".to_owned()], vec![]));
}

#[test]
fn a_line_ends_at_a_line_feed_at_both_marks_and_at_a_carriage_return() {
    for end in ["\n", "\r\n", "\r"] {
        let script = ["-- one", "CREATE TABLE a (id INT);", "", "CREATE TABLE b (", "  \u{e9}\u{e9} INT, , c INT", ");"].join(end);
        let schema = auto(&script);
        assert_eq!(schema.tables.iter().map(|table| table.line).collect::<Vec<_>>(), [2, 4], "{end:?}");
        assert_eq!(problems(&schema), [(5, "empty_element", "b", ",")], "{end:?}");
        assert_eq!(schema.problems[0].column, 11, "characters are counted, not bytes: {end:?}");
    }
}

#[test]
fn a_file_that_holds_a_nul_is_no_script() {
    assert_eq!(read_bytes(b"PGDMP\0\x01 CREATE TABLE a (id INT);", None), Err(Error::NotText));
    assert_eq!(Error::NotText.to_string(), "this is not a text file: it holds a NUL character");
}
