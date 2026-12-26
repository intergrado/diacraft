use super::*;

#[test]
fn a_number_is_written_with_the_shortest_digits_that_read_back() {
    for (number, written) in [
        (0.1, "0.1"),
        (2.0, "2"),
        (-0.0, "-0"),
        (1e300, "1e300"),
        (1e-300, "1e-300"),
        (9_007_199_254_740_992.0, "9007199254740992"),
        (1e16, "10000000000000000"),
        // Plain digits past 2^53 are read as an identifier's, and an exponent as a number.
        (9_007_199_254_740_994.0, "9.007199254740994e15"),
    ] {
        let digits = digits(number).unwrap();
        assert_eq!(digits, written);
        assert_eq!(digits.parse::<f64>().unwrap().to_bits(), number.to_bits());
    }
    for number in [f64::MAX, f64::MIN_POSITIVE, 5e-324, 1.0 / 3.0, 1e21, 0.1 + 0.2] {
        assert_eq!(digits(number).unwrap().parse::<f64>().unwrap().to_bits(), number.to_bits());
    }
}

#[test]
fn a_number_that_is_not_finite_has_no_digits() {
    for number in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(digits(number), None);
    }
}

#[test]
fn the_characters_xml_does_not_allow_are_left_out_of_a_text() {
    let (text, cut) = kept("a\u{0}b\u{1}c\u{fffe}d\u{ffff}e\tf\ng\rh");
    assert_eq!(text, "abcde\tf\ng\rh");
    assert!(!cut);
}

#[test]
fn a_text_is_cut_at_the_characters_a_cell_holds_counted_in_utf16_units() {
    let exact = "x".repeat(MAX_FIELD_CHARS);
    assert_eq!(kept(&exact), (exact.as_str().into(), false));
    assert_eq!(kept(&format!("{exact}y")), (exact.as_str().into(), true));
    // An emoji is two units: one that does not fit whole is left out.
    let almost = "x".repeat(MAX_FIELD_CHARS - 1);
    assert_eq!(kept(&format!("{almost}\u{1f389}")), (almost.as_str().into(), true));
    // A text of many bytes and few units is not cut.
    let wide = "\u{4e00}".repeat(MAX_FIELD_CHARS);
    assert_eq!(kept(&wide), (wide.as_str().into(), false));
    // A character that is left out does not count.
    assert_eq!(kept(&format!("\u{1}{exact}")), (exact.as_str().into(), false));
}
