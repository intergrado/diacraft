use super::*;

/// The most levels open at a line of `text`, none past the limit.
fn deepest(text: &str) -> Option<usize> {
    let mut levels = Levels::default();
    text.split('\n').try_fold(0, |most: usize, line| levels.takes(line).then(|| most.max(levels.open.len())))
}

#[test]
fn quotes_and_lists_count_alike_wherever_they_stand_in_a_line() {
    for (text, levels) in [("a", 0), ("> a", 1), (">> a", 2), ("> - 1. a", 3), ("- - - a", 3), ("* + - 7) a", 4), ("-\ta", 1)] {
        assert_eq!(deepest(text), Some(levels), "{text}");
    }
}

#[test]
fn a_list_goes_deeper_by_the_blanks_before_its_mark() {
    assert_eq!(deepest("- a\n  - b\n    - c\n- d"), Some(3));
    assert_eq!(deepest("1. a\n   - b\n2. c\n3. d"), Some(2));
    assert_eq!(deepest("- a\n\t- b"), Some(2));
    // The items of one list do not stand in each other, however many they are.
    assert_eq!(deepest(&"1. a\n".repeat(100)), Some(1));
    assert_eq!(deepest(&"2. a\n\n".repeat(100)), Some(1));
}

#[test]
fn a_paragraph_goes_on_without_the_marks_of_its_quote() {
    // A number other than 1 does not end the quote's paragraph, so the third line counts as one in the quote.
    assert_eq!(deepest("> a\nb\n2. c"), Some(2));
    assert_eq!(deepest("> a\n\n2. c"), Some(1));
    assert_eq!(deepest("> a\n# b\n2. c"), Some(1));
    assert_eq!(deepest("> a\n#b\n2. c"), Some(2));
    assert_eq!(deepest("> a\n```\n2. c"), Some(1));
}

#[test]
fn a_line_across_the_page_and_a_line_of_code_open_nothing() {
    for text in ["- - -", "* * * *", "    - a", "\t> a", "-a", "1.a", "1234567890. a", "**a**"] {
        assert_eq!(deepest(text), Some(0), "{text}");
    }
    assert_eq!(deepest("-     - a"), Some(1));
}

#[test]
fn the_thirty_second_level_fits_and_the_next_does_not() {
    for (mark, levels) in [(">", 1), ("> ", 1), ("- ", 1), ("* + ", 2), ("1. ", 1)] {
        let marks = mark.repeat(MAX_LEVELS / levels);
        assert_eq!(deepest(&format!("{marks}a")), Some(MAX_LEVELS), "{mark}");
        assert!(!Levels::fit(&format!("{marks}> a")), "{mark}");
    }
    let steps = |count: usize| (0..count).map(|level| format!("{}- a\n", "  ".repeat(level))).collect::<String>();
    assert_eq!(deepest(&steps(MAX_LEVELS)), Some(MAX_LEVELS));
    assert!(!Levels::fit(&steps(MAX_LEVELS + 1)));
}
