use super::*;

#[test]
fn rounding_writes_plain_decimals() {
    assert_eq!(round_to(2.5, 1).as_deref(), Some("2"), "2.5 to one digit is 2 (round half to even)");
    assert_eq!(round_to(2.5, 2).as_deref(), Some("2.5"));
    assert_eq!(round_to(1234.5678, 6).as_deref(), Some("1234.57"));
    assert_eq!(round_to(0.000_123_4, 3).as_deref(), Some("0.000123"));
    assert_eq!(round_to(-0.5, 1).as_deref(), Some("-0.5"));
    assert_eq!(round_to(1.0e10, 1).as_deref(), Some("10000000000"));
    assert_eq!(round_to(0.0, 3).as_deref(), Some("0"));
    assert_eq!(round_to(-0.0, 3).as_deref(), Some("0"));
}

#[test]
fn lengths_a_file_holds_come_back_in_their_own_text() {
    for (text, unit) in [
        ("2.5", LenUnit::Cm),
        ("29.7", LenUnit::Cm),
        ("0.35", LenUnit::Cm),
        ("-5.7", LenUnit::Cm),
        ("25.4", LenUnit::Mm),
        ("8.5", LenUnit::In),
        ("10.5", LenUnit::Pt),
    ] {
        let inches = length(&format!("{text}{}", unit_suffix(unit))).map(|l| l.inches).unwrap_or(f64::NAN);
        assert_eq!(length_text(inches, unit).as_deref(), Some(format!("{text}{}", unit_suffix(unit)).as_str()), "{text}");
    }
}

#[test]
fn a_value_a_calculation_made_is_written_as_the_decimal_within_the_tolerance_of_it() {
    let base = length("2.5cm").map(|l| l.inches).unwrap_or(f64::NAN);
    // A few units in the last place away, and the tolerance's own distance (1E-12 of an inch, and a part for each inch of the size).
    assert_eq!(length_text(base + 3e-16, LenUnit::Cm).as_deref(), Some("2.5cm"));
    assert_eq!(length_text(base + 1e-12, LenUnit::Cm).as_deref(), Some("2.5cm"));
    assert_eq!(length_text(base - 1e-12, LenUnit::Cm).as_deref(), Some("2.5cm"));
    // In a small unit the tolerance is many digits of the value, and it is still the short decimal: 2.5pt a trillionth of an inch away.
    let pt = length("2.5pt").map(|l| l.inches).unwrap_or(f64::NAN);
    assert_eq!(length_text(pt + 1e-12, LenUnit::Pt).as_deref(), Some("2.5pt"));
    assert_eq!(length_text(pt - 1e-12, LenUnit::Pt).as_deref(), Some("2.5pt"));
    // Past it the value is not that decimal.
    assert_ne!(length_text(base + 1e-9, LenUnit::Cm).as_deref(), Some("2.5cm"));
    // Two lengths are the same length within the tolerance scaled by their size.
    assert!(same(1.0, 1.0));
    assert!(same(1.0, 1.0 + 1.5e-12) && same(1.0 + 1.5e-12, 1.0));
    assert!(!same(1.0, 1.0 + 3e-12));
    assert!(same(1000.0, 1000.0 + 5e-10));
    assert!(!same(1000.0, 1000.0 + 2e-9));
    assert!(!same(0.0, 5e-12));
}

/// Two sums that come to one length but for their last bit are one number, which is the same length to a save as either.
#[test]
fn a_length_is_told_in_the_digits_that_a_save_tells_lengths_by() {
    assert_eq!((rounded(0.75), rounded(0.750_000_000_000_000_1), rounded(-0.1 - 0.2)), (0.75, 0.75, -0.3));
    let third = 100.0 / 72.0;
    assert_eq!(rounded(third), rounded(f64::from_bits(third.to_bits() + 1)));
    for length in [0.0, 1e-9, 0.099_999_999_999_999_9, 1.0 / 3.0, 9.999_999_999_999_9, 41.7 / 2.54, 1_234.567_890_123_456_7, -7.0 / 3.0] {
        assert!(same(rounded(length), length), "{length}");
    }
    assert!(rounded(f64::NAN).is_nan() && rounded(f64::INFINITY).is_infinite());
}

#[test]
fn the_largest_length_written_is_a_quadrillion_of_the_unit() {
    assert_eq!(length_text(1e15, LenUnit::In).as_deref(), Some("1000000000000000in"));
    assert!(length_text(1.0001e15, LenUnit::In).is_none());
    assert!(length_text(-1.0001e15, LenUnit::In).is_none());
    assert_eq!(length_text(-1e15, LenUnit::In).as_deref(), Some("-1000000000000000in"));
}

#[test]
fn what_cannot_be_written_is_none() {
    assert_eq!(length_text(f64::NAN, LenUnit::Cm), None);
    assert_eq!(length_text(f64::INFINITY, LenUnit::Cm), None);
    assert_eq!(length_text(1e300, LenUnit::In), None);
    assert_eq!(length_text(0.0, LenUnit::Cm).as_deref(), Some("0cm"));
    assert_eq!(length_text(-0.0, LenUnit::Mm).as_deref(), Some("0mm"));
}
