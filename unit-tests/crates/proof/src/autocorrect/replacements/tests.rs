use super::*;

fn list(rows: &[(&str, &str)]) -> Replacements {
    let mut list = Replacements::default();
    for (typed, replacement) in rows {
        list.set(typed, replacement).expect("a row within the limits");
    }
    list
}

fn line(line: usize, why: RowError) -> ListError {
    ListError::Line { line, why }
}

#[test]
fn english_has_a_list_and_no_other_language_has_one() {
    for language in ["en", "en-US", "en-GB", "EN-us", "en_US"] {
        assert_eq!(Replacements::default_for(language).len(), english::ENGLISH.len(), "{language}: no row stands twice");
    }
    for language in ["", "de-DE", "x-none", "eng-US", "fr"] {
        assert!(Replacements::default_for(language).is_empty(), "{language:?}");
    }
}

#[test]
fn every_row_of_the_english_list_can_stand_in_a_file() {
    let english = Replacements::default_for("en-US");
    for (typed, replacement) in english.rows() {
        assert_eq!(check_row(typed, replacement), Ok(()), "{typed:?}");
        assert_eq!(english.get(replacement), None, "{typed:?}: a replacement is no row, so one correction needs no second");
    }
    assert_eq!(Replacements::parse(&english.write()), Ok(english));
}

#[test]
fn a_file_is_read_row_by_row() {
    let read = Replacements::parse("\u{feff}teh\tthe\r\n\n  \nsig\tOne\\tTwo\\nC:\\\\\nteh\tTHE\ngone\t".as_bytes());
    assert_eq!(read, Ok(list(&[("teh", "THE"), ("sig", "One\tTwo\nC:\\"), ("gone", "")])));
    assert_eq!(Replacements::parse(b""), Ok(Replacements::default()));
}

#[test]
fn a_file_is_written_sorted_with_its_escapes() {
    let written = list(&[("sig", "One\tTwo\nC:\\"), ("a\tb", ""), ("teh", "the")]).write();
    assert_eq!(String::from_utf8(written).as_deref(), Ok("a\\tb\t\nsig\tOne\\tTwo\\nC:\\\\\nteh\tthe\n"));
    assert!(Replacements::default().write().is_empty());
}

#[test]
fn a_line_that_is_no_row_is_refused_with_its_number() {
    for (text, refused) in [
        ("a\tb\nteh the\n", line(2, RowError::Tabs)),
        ("a\tb\tc\n", line(1, RowError::Tabs)),
        ("\tthe\n", line(1, RowError::Empty)),
        ("a\t\\x\n", line(1, RowError::Escape)),
        ("a\tb\\\n", line(1, RowError::Escape)),
        ("a\tb\u{7}\n", line(1, RowError::Control)),
        ("a\tb\r\r\n", line(1, RowError::Control)),
        ("\n\na\tb\u{feff}\n", line(3, RowError::Control)),
    ] {
        assert_eq!(Replacements::parse(text.as_bytes()), Err(refused), "{text:?}");
    }
    assert_eq!(Replacements::parse(b"a\t\xff\n"), Err(ListError::NotText));
}

#[test]
fn a_row_at_its_limits_is_taken_and_one_character_more_is_refused() {
    let (typed, replacement) = ("é".repeat(MAX_TYPED_CHARS), "é".repeat(MAX_REPLACEMENT_CHARS));
    let mut taken = list(&[(typed.as_str(), replacement.as_str())]);
    let before = taken.clone();
    assert_eq!(taken.set(&format!("{typed}é"), "x"), Err(RowError::TypedTooLong.into()));
    assert_eq!(taken.set("x", &format!("{replacement}é")), Err(RowError::ReplacementTooLong.into()));
    assert_eq!(taken.set("  ", "x"), Err(RowError::Empty.into()));
    assert_eq!(taken, before, "a row refused leaves the list as it was");
    assert_eq!(Replacements::parse(&taken.write()), Ok(taken));
}

#[test]
fn a_list_at_its_count_of_rows_takes_no_other_but_still_changes_one() {
    let text: String = (0..MAX_ROWS).map(|n| format!("w{n}\tx\n")).collect();
    let mut full = Replacements::parse(text.as_bytes()).expect("a full list");
    assert_eq!(full.len(), MAX_ROWS);
    assert_eq!(full.set("more", "x"), Err(ListError::TooMany));
    assert_eq!((full.len(), full.get("more")), (MAX_ROWS, None));
    assert_eq!(full.set("w1", "y"), Ok(()));
    assert_eq!(full.get("w1"), Some("y"));
    assert_eq!(Replacements::parse(format!("{text}more\tx\n").as_bytes()), Err(ListError::TooMany));
}

#[test]
fn a_list_past_its_bytes_is_refused_and_the_row_that_would_make_it_so_is_not_kept() {
    assert_eq!(Replacements::parse(&vec![b' '; MAX_LIST_BYTES + 1]), Err(ListError::TooBig));
    let long = "x".repeat(MAX_REPLACEMENT_CHARS);
    let mut big = Replacements::default();
    let refused = (0..MAX_ROWS).find_map(|n| big.set(&format!("w{n}"), &long).err());
    assert_eq!(refused, Some(ListError::TooBig));
    let written = big.write();
    assert!(written.len() <= MAX_LIST_BYTES && written.len() + 2 * MAX_REPLACEMENT_CHARS > MAX_LIST_BYTES, "{}", written.len());
    assert_eq!(Replacements::parse(&written), Ok(big.clone()));
    let kept = big.clone();
    assert_eq!(big.set("w0", &"é".repeat(MAX_REPLACEMENT_CHARS)), Err(ListError::TooBig), "a longer replacement of a row");
    assert_eq!(big, kept);
}

#[test]
fn a_row_is_removed_once() {
    let mut rows = list(&[("teh", "the")]);
    assert!(rows.remove("teh"));
    assert!(!rows.remove("teh"));
    assert!(rows.is_empty());
}

#[test]
fn what_is_refused_is_said_in_words() {
    for (refused, words) in [
        (ListError::NotText, "the list is not UTF-8 text"),
        (ListError::TooBig, "the list would be more than 1,048,576 bytes"),
        (ListError::TooMany, "the list would have more than 10,000 rows"),
        (RowError::TypedTooLong.into(), "the text to replace is at most 64 characters"),
        (line(7, RowError::ReplacementTooLong), "line 7: a replacement is at most 1,024 characters"),
        (line(1, RowError::Tabs), "line 1: a row is the text to replace, one tab and its replacement"),
    ] {
        assert_eq!(refused.to_string(), words);
    }
}
