use super::*;

#[test]
fn a_number_is_as_short_as_three_places_allow() {
    let numbers = [
        (0.0, "0"),
        (-0.0, "0"),
        (-0.0004, "0"),
        (0.0005, "0.001"),
        (-0.0005, "-0.001"),
        (0.1 + 0.2, "0.3"),
        (81.0, "81"),
        (100.0, "100"),
        (122.4, "122.4"),
        (0.05, "0.05"),
        (-12.345_6, "-12.346"),
        (999_999.999_6, "1000000"),
        (-1_000_000.0, "-1000000"),
        (1e12, "1000000000000"),
    ];
    for (value, text) in numbers {
        assert_eq!(number(value).as_deref(), Some(text), "{value}");
    }
}

#[test]
fn what_has_no_three_places_is_no_number() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e13, -1e300] {
        assert_eq!(number(value), None, "{value}");
    }
}

#[test]
fn a_number_reads_back_within_half_a_thousandth() {
    for step in -40_000..40_000 {
        let value = f64::from(step) * 0.01234;
        let read: f64 = number(value).unwrap().parse().unwrap();
        assert!((read - value).abs() <= 0.000_500_001, "{value} reads back as {read}");
    }
}
