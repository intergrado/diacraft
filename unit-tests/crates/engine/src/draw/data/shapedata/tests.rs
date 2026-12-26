use super::*;

#[test]
fn a_type_cell_is_a_whole_number_or_of_an_unknown_type() {
    assert_eq!(type_number(5.0), Some(5));
    assert_eq!(type_number(-1.0), Some(-1));
    assert_eq!(type_number(-0.0), Some(0));
    for n in [2.5, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1.0e300, 9_007_199_254_740_994.0] {
        assert_eq!(type_number(n), None, "{n}");
    }
    assert_eq!(type_number(2.5).and_then(Kind::from_code), None, "not the 3 it rounds to");
}

#[test]
fn a_language_is_a_tag_and_a_calendar_one_of_fourteen() {
    for tag in ["en-US", "de-DE", "zh-Hant-TW", "es-419", "en", "sgn-BE-FR", "abcdefgh"] {
        assert!(is_language_tag(tag), "{tag}");
    }
    for bad in ["", "e", "-en", "en-", "en--US", "en US", "en_US", "1033", "abcdefghi", "en-abcdefghi", "\u{e9}n-US", &"en-".repeat(30)] {
        assert!(!is_language_tag(bad), "{bad}");
    }
    assert_eq!(
        (calendar_name(0), calendar_name(4), calendar_name(12), calendar_name(13)),
        (Some("Western"), Some("Japanese Emperor"), Some("Gregorian Arabic"), Some("Um-al-Qura"))
    );
    assert_eq!(calendar_name(14), None);
    assert_eq!(calendar_name(u32::MAX), None);
}

#[test]
fn a_date_never_set_is_a_plain_zero() {
    assert!(is_unset_date(Kind::Date, "0", None));
    assert!(is_unset_date(Kind::Date, " 0 ", Some("")));
    assert!(!is_unset_date(Kind::Date, "0", Some("DATE")), "the serial 0 with its unit is set");
    assert!(!is_unset_date(Kind::Date, "2026-03-04T00:00:00", Some("DATE")));
    assert!(!is_unset_date(Kind::Date, "1", None));
    assert!(!is_unset_date(Kind::Currency, "0", None), "the rule is a date's");
    assert_eq!(Stored::clear(Kind::Date), Stored::of("0", None));
    assert_eq!(shown_of(Kind::Date, "0", None, ""), "");
    assert_eq!(shown_of(Kind::Date, "0", Some("DATE"), ""), "12/30/1899");
}

#[test]
fn numbers_show_with_thousands_marks() {
    assert_eq!(grouped(1234.5, 2), "1,234.50");
    assert_eq!(grouped(0.0, 2), "0.00");
    assert_eq!(grouped(999.0, 0), "999");
    assert_eq!(grouped(1000.0, 0), "1,000");
    assert_eq!(grouped(1_234_567.891, 2), "1,234,567.89");
    assert_eq!(grouped(-1234.5, 2), "-1,234.50");
    assert_eq!(grouped(-0.001, 2), "0.00", "no minus sign on a zero");
}
