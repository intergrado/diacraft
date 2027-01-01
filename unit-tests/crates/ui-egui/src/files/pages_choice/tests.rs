use super::*;

#[test]
fn a_range_is_two_whole_numbers_from_1_to_the_last_page_and_from_is_not_after_to() {
    assert_eq!(range_of("1", "3", 3), Ok(1..=3));
    assert_eq!(range_of(" 2 ", "2", 5), Ok(2..=2));
    let words = "Type page numbers from 1 to 3, with From not after To.".to_owned();
    for (from, to) in [
        ("0", "2"),
        ("1", "4"),
        ("3", "2"),
        ("", "2"),
        ("1", ""),
        ("a", "2"),
        ("1.5", "2"),
        ("-1", "2"),
        ("+1", "2"),
        ("1", "99999999999999999999999"),
    ] {
        assert_eq!(range_of(from, to, 3), Err(words.clone()), "{from:?} {to:?}");
    }
    assert!(range_of("1", "1", 0).is_err(), "no page to name");
}
