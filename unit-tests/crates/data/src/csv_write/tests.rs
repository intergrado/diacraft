use super::*;
use crate::{Encoding, MAX_COLUMNS};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

/// Fields that a spreadsheet splitting at tabs and line ends would run part of, and fields it would not.
const BROKEN: [&str; 9] = ["a\t=1+2", "b\r\n @x", "c\n\n+SUM(A1)", "d\t\"=1", "e\nf", "g\t-5", "\t=1", "'=2+3", "h\t'=1"];

pub(super) fn bom(text: &str) -> String {
    format!("\u{feff}{text}")
}

/// `text` as a UTF-16 little-endian file has it, after the mark `FF FE`.
fn utf16(text: &str) -> Vec<u8> {
    [0xff, 0xfe].into_iter().chain(text.encode_utf16().flat_map(u16::to_le_bytes)).collect()
}

#[test]
fn a_file_begins_with_the_byte_order_mark_and_every_record_ends_in_crlf() {
    let written = write_table(&["A", "B"], &[vec!["1", "2"], vec!["3", "4"]], Separator::Comma, 1 << 20).unwrap();
    assert_eq!(written.bytes, b"\xEF\xBB\xBFA,B\r\n1,2\r\n3,4\r\n");
    assert_eq!((written.records, written.guarded, written.cut), (3, 0, 0));
    let empty = Writer::new(Separator::Comma, 10).unwrap();
    assert_eq!((empty.records(), empty.byte_len()), (0, 3));
    assert_eq!(empty.finish().bytes, BYTE_ORDER_MARK);
}

#[test]
fn a_utf16_file_begins_with_ff_fe_and_is_utf16_little_endian_throughout() {
    let mut writer = Writer::new_utf16(Separator::Comma, 1 << 20).unwrap();
    writer.record(&["Name", "Title"]).unwrap();
    writer.record(&["Zo\u{eb} \u{1d49c}", "Costa, \"Rui\""]).unwrap();
    writer.record(&["=1+2", "a\nb"]).unwrap();
    let written = writer.finish();
    let expected = "Name,Title\r\nZo\u{eb} \u{1d49c},\"Costa, \"\"Rui\"\"\"\r\n'=1+2,\"a\nb\"\r\n";
    assert_eq!(written.bytes, utf16(expected));
    assert_eq!((written.records, written.guarded, written.cut), (3, 1, 0));
}

#[test]
fn a_utf16_field_is_guarded_after_a_tab_or_a_line_break_too() {
    let mut writer = Writer::new_utf16(Separator::Comma, 1 << 20).unwrap();
    writer.record(&BROKEN).unwrap();
    let written = writer.finish();
    let expected = "a\t'=1+2,\"b\r\n' @x\",\"c\n\n'+SUM(A1)\",\"d\t'\"\"=1\",\"e\nf\",g\t-5,'\t'=1,''=2+3,h\t''=1\r\n";
    assert_eq!(written.bytes, utf16(expected));
    assert_eq!(written.guarded, 7, "a field counts once, however many quotes it gets");
    let table = crate::Source::open(crate::Format::Csv, &written.bytes).unwrap().table(0, false).unwrap();
    let read: Vec<String> = table.rows[0].iter().map(|cell| unguarded_in(&cell.display(), Encoding::Utf16).into_owned()).collect();
    assert_eq!(read, BROKEN);
}

#[test]
fn a_utf8_field_is_not_guarded_after_a_tab_or_a_line_break() {
    let mut writer = Writer::new(Separator::Comma, 1 << 20).unwrap();
    writer.record(&["a\t=1+2", "c\n+1+1"]).unwrap();
    let written = writer.finish();
    assert_eq!(written.bytes, "\u{feff}a\t=1+2,\"c\n+1+1\"\r\n".as_bytes(), "a comma splits it, and the quotes hold the field together");
    assert_eq!(written.guarded, 0);
}

#[test]
fn unguarded_takes_back_the_quotes_after_tabs_and_line_breaks() {
    let read = |text| unguarded_in(text, Encoding::Utf16).into_owned();
    assert_eq!(read("x\t'=1"), "x\t=1");
    assert_eq!(read("x\r\n' @y\n'=2"), "x\r\n @y\n=2");
    assert_eq!(read("''=x"), "'=x", "the value's own quote stays");
    // A quote before anything a spreadsheet would not run, or after no tab and no break, stays.
    for text in ["x\t'-5", "x\t'kept", "x'=1", "x\n' ", "'kept", "'"] {
        assert_eq!(read(text), text, "{text:?}");
    }
    // A UTF-8 file has its guard at the start of a field only.
    assert_eq!(unguarded_in("x\t'=1", Encoding::Utf8), "x\t'=1");
    assert_eq!(unguarded_in("'=1", Encoding::Utf8), "=1");
}

#[test]
fn a_utf16_writer_counts_the_bytes_of_the_file_against_its_cap() {
    // The mark, `a,b` and its CR LF, then `c,d` and its CR LF: two bytes a character.
    let exact = utf16("a,b\r\nc,d\r\n").len();
    let mut writer = Writer::new_utf16(Separator::Comma, exact).unwrap();
    writer.record(&["a", "b"]).unwrap();
    let before = writer.byte_len();
    assert!(matches!(writer.record(&["c", "dd"]), Err(Error::Limit("file bytes"))));
    assert_eq!((writer.byte_len(), writer.records()), (before, 1), "a refused record changes nothing");
    writer.record(&["c", "d"]).unwrap();
    assert_eq!(writer.finish().bytes, utf16("a,b\r\nc,d\r\n"));
    assert!(matches!(Writer::new_utf16(Separator::Comma, 1), Err(Error::Limit("file bytes"))));
}

#[test]
fn a_field_a_spreadsheet_would_run_gets_a_quote_before_it_and_is_counted() {
    let rows: &[&[&str]] = &[&["=1+2", "+SUM(A1)", "-1+2", "@cmd", "\u{ff1d}1", "\u{ff0b}1", "\u{ff0d}1", "\u{ff20}x", "=a,b", "-", "+", "'=kept"]];
    let mut writer = Writer::new(Separator::Comma, 1 << 20).unwrap();
    writer.record(rows[0]).unwrap();
    let written = writer.finish();
    let text = String::from_utf8(written.bytes).unwrap();
    assert_eq!(text, bom("'=1+2,'+SUM(A1),'-1+2,'@cmd,'\u{ff1d}1,'\u{ff0b}1,'\u{ff0d}1,'\u{ff20}x,\"'=a,b\",'-,'+,'=kept\r\n"));
    assert_eq!(written.guarded, 11, "eleven fields were marked: the last is only a field that begins with a quote");
}

#[test]
fn a_field_that_begins_with_a_tab_a_line_break_or_blanks_before_a_formula_is_guarded_too() {
    let rows: &[&[&str]] = &[&["\t1", "\r2", "\nx", " =1+2", "\u{a0}@x", "\t -5+1", " -5", "  +3.25", "x =1", "\u{3000}\u{ff1d}1", " "]];
    let mut writer = Writer::new(Separator::Comma, 1 << 20).unwrap();
    writer.record(rows[0]).unwrap();
    let written = writer.finish();
    let text = String::from_utf8(written.bytes).unwrap();
    assert_eq!(text, bom("'\t1,\"'\r2\",\"'\nx\",' =1+2,'\u{a0}@x,'\t -5+1,\" -5\",\"  +3.25\",x =1,'\u{3000}\u{ff1d}1,\" \"\r\n"));
    assert_eq!(written.guarded, 7, "a plain number after blanks and a formula start after other text are not marked");
}

#[test]
fn a_plain_number_is_written_as_it_is() {
    let numbers = ["-5", "+3.25", "-0.5", "+.5", "-5.", "-1e3", "+2.5E-4", "-12E+7", "5"];
    let notes = ["-", "+.", "-.e1", "-1e", "-1e+", "-1.2.3", "-5 ", "-5a", "- 5", "+-5", "-5e3.1", "--5", "-１"];
    let row: Vec<&str> = numbers.iter().chain(notes.iter()).copied().collect();
    let mut writer = Writer::new(Separator::Semicolon, 1 << 20).unwrap();
    writer.record(&row).unwrap();
    let written = writer.finish();
    let text = String::from_utf8(written.bytes).unwrap();
    let parts: Vec<&str> = text.trim_start_matches('\u{feff}').trim_end().split(';').collect();
    assert_eq!(&parts[..numbers.len()], &numbers, "no number is marked");
    for (made, note) in parts[numbers.len()..].iter().zip(notes) {
        assert_eq!(made.trim_matches('"'), format!("'{note}"), "{note:?} is no plain number");
    }
    assert_eq!(written.guarded, notes.len());
}

#[test]
fn a_field_past_the_cap_ends_in_an_ellipsis_and_is_counted() {
    let long = "x".repeat(40_000);
    let exact = "y".repeat(MAX_FIELD_CHARS);
    let short = "z".repeat(200);
    let mut writer = Writer::new(Separator::Comma, 1 << 20).unwrap();
    writer.record(&[long.as_str(), exact.as_str(), short.as_str()]).unwrap();
    let written = writer.finish();
    let text = String::from_utf8(written.bytes).unwrap();
    let fields: Vec<&str> = text.trim_start_matches('\u{feff}').trim_end().split(',').collect();
    assert_eq!(fields[0].chars().count(), MAX_FIELD_CHARS);
    assert!(fields[0].ends_with(ELLIPSIS) && fields[0].starts_with("xxx"));
    assert_eq!(fields[1], exact, "a field of the cap's length is whole");
    assert_eq!(fields[2], short);
    assert_eq!(written.cut, 1);
}

#[test]
fn the_guards_quote_counts_toward_the_cap() {
    let formula = format!("={}", "a".repeat(MAX_FIELD_CHARS));
    let mut writer = Writer::new(Separator::Comma, 1 << 20).unwrap();
    writer.record(&[formula.as_str()]).unwrap();
    let written = writer.finish();
    let text = String::from_utf8(written.bytes).unwrap();
    let field = text.trim_start_matches('\u{feff}').trim_end();
    assert_eq!(field.chars().count(), MAX_FIELD_CHARS);
    assert!(field.starts_with("'=a") && field.ends_with(ELLIPSIS));
    assert_eq!((written.guarded, written.cut), (1, 1));
}

#[test]
fn a_record_past_the_byte_cap_is_refused_and_changes_nothing() {
    let mut writer = Writer::new(Separator::Comma, 3 + 5 + 7).unwrap();
    writer.record(&["a", "b"]).unwrap();
    let before = writer.byte_len();
    assert!(matches!(writer.record(&["=bad", "a long field"]), Err(Error::Limit("file bytes"))));
    assert_eq!((writer.byte_len(), writer.records()), (before, 1));
    writer.record(&["c", "d"]).unwrap();
    let written = writer.finish();
    assert_eq!(written.bytes, b"\xEF\xBB\xBFa,b\r\nc,d\r\n");
    assert_eq!((written.guarded, written.cut), (0, 0), "a refused record counts nothing");
    assert!(matches!(write_table(&["a"], &[vec!["bb"]], Separator::Comma, 3 + 3 + 4 - 1), Err(Error::Limit("file bytes"))));
    assert!(write_table(&["a"], &[vec!["bb"]], Separator::Comma, 3 + 3 + 4).is_ok());
    assert!(matches!(Writer::new(Separator::Comma, 2), Err(Error::Limit("file bytes"))));
}

#[test]
fn records_have_the_header_s_width() {
    let mut writer = Writer::new(Separator::Comma, 1 << 20).unwrap();
    assert!(matches!(writer.record::<&str>(&[]), Err(Error::Invalid(_))));
    writer.record(&["a", "b"]).unwrap();
    assert!(matches!(writer.record(&["only"]), Err(Error::Invalid(_))));
    assert!(matches!(writer.record(&["1", "2", "3"]), Err(Error::Invalid(_))));
    assert_eq!(writer.records(), 1);
    let wide = vec!["x"; MAX_COLUMNS + 1];
    assert!(matches!(Writer::new(Separator::Comma, 1 << 20).unwrap().record(&wide), Err(Error::Limit("columns"))));
}

#[test]
fn unguarded_takes_back_the_quote_the_guard_put_and_no_other() {
    let guarded = [
        "=1+2",
        "+SUM(A1)",
        "-1+2",
        "@cmd",
        "\u{ff1d}1",
        "\u{ff0b}1",
        "\u{ff0d}1",
        "\u{ff20}x",
        "=a,b",
        "-",
        "+",
        "\t1",
        "\r2",
        "\nx",
        " =1+2",
        "\u{a0}@x",
        "\t -5+1",
        "\u{3000}\u{ff1d}1",
        "+351 21 000",
    ];
    for text in guarded {
        assert_eq!(unguarded(&format!("'{text}")), text, "{text:?}");
    }
    // A text the guard leaves alone keeps a quote it has: a plain number, words, a quote alone, a second quote.
    for text in ["'-5", "'+3.25", "' -5", "'", "'kept", "''=x", "'x =1", "plain", "", "=1+2", "-5"] {
        assert_eq!(unguarded(text), text, "{text:?}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))), ..ProptestConfig::default() })]
    #[test]
    fn what_the_writer_guards_reads_back_as_it_was(text in "[ \t\r\n=+\\-@'a1.]{0,12}") {
        prop_assume!(writer::would_run(&text));
        let mut made = Writer::new(Separator::Comma, 1 << 20).unwrap();
        made.record(&[text.as_str(), "x"]).unwrap();
        let written = made.finish();
        prop_assert_eq!(written.guarded, 1);
        let read = crate::Source::open(crate::Format::Csv, &written.bytes).unwrap().table(0, false).unwrap();
        let crate::Cell::Text(field) = &read.rows[0][0] else { panic!("a guarded text is a text") };
        prop_assert_eq!(unguarded(field), text.as_str());
    }

    #[test]
    fn what_a_utf16_writer_guards_reads_back_as_it_was(text in "[ \t\r\n=+\\-@'\"a1.]{0,12}") {
        let mut made = Writer::new_utf16(Separator::Comma, 1 << 20).unwrap();
        made.record(&[text.as_str(), "x"]).unwrap();
        let read = crate::Source::open(crate::Format::Csv, &made.finish().bytes).unwrap().table(0, false).unwrap();
        let got = read.rows[0][0].display().into_owned();
        prop_assert_eq!(unguarded_in(&got, Encoding::Utf16), text.as_str());
    }
}
