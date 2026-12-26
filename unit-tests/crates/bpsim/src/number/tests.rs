use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

use super::*;

#[test]
fn a_number_is_a_finite_decimal_and_nothing_else() {
    let read = [("0", 0.0), (" 1.5 ", 1.5), ("\t-2\n", -2.0), ("+3", 3.0), (".5", 0.5), ("5.", 5.0), ("1.5e1", 15.0), ("2E-2", 0.02), ("-0", 0.0)];
    for (text, number) in read {
        assert_eq!(super::read(text), Some(number), "{text}");
    }
    for text in
        ["", " ", "+", "-", ".", "e5", "1e", "NaN", "INF", "-INF", "inf", "infinity", "1e400", "-1e400", "0x10", "1,5", "1 2", "1_000", "\u{661}"]
    {
        assert_eq!(super::read(text), None, "{text}");
    }
}

#[test]
fn a_whole_number_is_tested_against_its_bound_first() {
    assert_eq!((whole("7", 10), whole("7.0", 10), whole("1e1", 10), whole("0", 0)), (Some(7), Some(7), Some(10), Some(0)));
    for text in ["11", "7.5", "-1", "1e300", "NaN", "4294967296"] {
        assert_eq!(whole(text, 10), None, "{text}");
    }
    assert_eq!(whole("4294967295", u32::MAX), Some(u32::MAX));
}

#[test]
fn a_number_is_written_in_its_shortest_digits() {
    let rows = [
        (0.0, "0"),
        (-0.0, "0"),
        (3.0, "3"),
        (0.1, "0.1"),
        (12.5, "12.5"),
        (1e15, "1000000000000000"),
        (1e300, "1e300"),
        (1e-7, "1e-7"),
        (-2.5, "-2.5"),
    ];
    for (number, text) in rows {
        assert_eq!(write(number), text);
    }
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))), ..ProptestConfig::default() })]
    #[test]
    fn a_number_written_and_read_again_is_the_same(number in proptest::num::f64::NORMAL | proptest::num::f64::SUBNORMAL | proptest::num::f64::ZERO) {
        prop_assert_eq!(super::read(&write(number)), Some(number));
    }
}
