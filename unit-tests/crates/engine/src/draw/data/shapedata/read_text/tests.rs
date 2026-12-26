use super::*;

#[test]
fn a_text_is_cut_and_charged_before_it_is_kept() {
    let mut spent = 0;
    assert_eq!(take("hello", 3, &mut spent).unwrap(), "hel");
    assert_eq!(spent, 3);
    let mut spent = MAX_READ_BYTES - 2;
    assert!(take("hello", 10, &mut spent).is_err());
    let mut spent = 0;
    assert_eq!(take("\u{e9}\u{e9}\u{e9}", 2, &mut spent).unwrap(), "\u{e9}\u{e9}", "cut where a character ends");
    assert_eq!(spent, 4);
}
