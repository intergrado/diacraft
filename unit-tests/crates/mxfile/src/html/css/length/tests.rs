use super::*;

fn parsed(text: &str) -> Option<(f64, Unit)> {
    Length::parse(text).map(|l| (l.value, l.unit))
}

#[test]
fn a_length_is_a_number_with_a_unit_in_any_case() {
    assert_eq!(parsed("20px"), Some((20.0, Unit::Px)));
    assert_eq!(parsed(" 20PX "), Some((20.0, Unit::Px)));
    assert_eq!(parsed("9pt"), Some((12.0, Unit::Px)));
    assert_eq!(parsed("2pc"), Some((32.0, Unit::Px)));
    assert_eq!(parsed("1in"), Some((96.0, Unit::Px)));
    assert_eq!(parsed("10cm"), Some((378.0, Unit::Px)));
    assert_eq!(parsed("10mm"), Some((37.8, Unit::Px)));
    assert_eq!(parsed("100q"), Some((94.5, Unit::Px)));
    assert_eq!(parsed("1.5em"), Some((1.5, Unit::Em)));
    assert_eq!(parsed("2ex"), Some((1.0, Unit::Em)));
    assert_eq!(parsed("2CH"), Some((1.0, Unit::Em)));
    assert_eq!(parsed("2rem"), Some((2.0, Unit::Rem)));
    assert_eq!(parsed("-4.5%"), Some((-4.5, Unit::Percent)));
    assert_eq!(parsed("+.5"), Some((0.5, Unit::Number)));
}

#[test]
fn a_length_may_have_an_exponent_and_an_e_with_no_digit_starts_a_unit() {
    assert_eq!(parsed("1e9px"), Some((1e9, Unit::Px)));
    assert_eq!(parsed("1E-2em"), Some((0.01, Unit::Em)));
    assert_eq!(parsed("2em"), Some((2.0, Unit::Em)));
}

#[test]
fn a_value_of_another_form_is_no_length() {
    for bad in ["", "px", ".", "-", "abc", "1..2px", "20 px", "20px20", "infinitypx", "NaNpx", "1e999px", "20vw", "1e+px", "12px;"] {
        assert_eq!(parsed(bad), None, "{bad:?}");
    }
}

#[test]
fn px_counts_an_em_from_the_given_size_and_has_no_share_or_bare_number() {
    let px = |text: &str| Length::parse(text).and_then(|l| l.px(20.0));
    assert_eq!(px("2em"), Some(40.0));
    assert_eq!(px("1ex"), Some(10.0));
    assert_eq!(px("1rem"), Some(16.0));
    assert_eq!(px("0"), Some(0.0));
    assert_eq!(px("3"), None);
    assert_eq!(px("50%"), None);
    assert_eq!(Length::parse("1e300em").and_then(|l| l.px(1e300)), None, "no number past every number");
}
