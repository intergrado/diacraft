use super::*;

fn chars(text: &str) -> Vec<char> {
    text.chars().collect()
}

#[test]
fn a_number_is_digits_with_what_stands_between_them_and_no_letter_before() {
    for text in ["6", "6.5", "1,200", "5-1/2", "2x4", "is 6", "¼", "(6", "6'2"] {
        assert!(ends_with_number(&chars(text)), "{text:?}");
    }
    for text in ["", "Q4", "6m", "6 ", "6.", "x", "_4", "\u{fffc}4"] {
        assert!(!ends_with_number(&chars(text)), "{text:?}");
    }
}

#[test]
fn a_quotation_is_open_until_its_closing_mark() {
    for (text, quoted) in [("", false), ("“", true), ("“step 1", true), ("“a” b", false), ("“a” “b", true), ("”", false)] {
        assert_eq!(is_open(&chars(text), '“', '”'), quoted, "{text:?}");
    }
    assert!(is_open(&chars("‘don’t"), '‘', '’'), "an apostrophe inside a word closes nothing");
    assert!(!is_open(&chars("‘dogs’ "), '‘', '’'));
}

#[test]
fn where_one_mark_opens_and_closes_each_closes_the_last() {
    for (text, quoted) in [("”a", true), ("”a” ", false), ("”a” ”b", true)] {
        assert_eq!(is_open(&chars(text), '”', '”'), quoted, "{text:?}");
    }
}

#[test]
fn a_year_is_two_digits_and_the_end_of_a_figure() {
    for text in ["99 ", "99.", "99)", "99-"] {
        assert!(begins_with_year(text), "{text:?}");
    }
    for text in ["", "9", "99", "999 ", "9 9 ", "99s", "a9 "] {
        assert!(!begins_with_year(text), "{text:?}");
    }
}
