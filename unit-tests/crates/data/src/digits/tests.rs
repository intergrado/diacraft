use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

use super::*;

#[test]
fn a_whole_number_past_two_to_the_53_loses_digits_unless_it_has_at_most_fifteen_before_its_zeros() {
    let lost = [
        "9007199254740993",
        "-9007199254740993",
        "+9007199254740993",
        "12345678901234567",
        "12345678901234568",
        "18446744073709551616",
        "0009007199254740993",
        "12345678901234567.0",
        "12345678901234567.89",
        "10000000000000000.5",
    ];
    for text in lost {
        assert!(loses_digits(text), "{text}");
    }
    let kept = [
        "",
        "0",
        "000",
        "4111111111111111",
        "9007199254740991",
        "9007199254740992",
        "-9007199254740992",
        "10000000000000000",
        "10000000000000000.00",
        "22139000000000000",
        "123456789012345000000000",
        "0.12345678901234567890",
        "123456789012345.678",
        "1.2345678901234568E16",
        "12345678901234567e0",
        "12345678901234567 USD",
        "12,345,678,901,234,567",
        "n/a",
    ];
    for text in kept {
        assert!(!loses_digits(text), "{text}");
    }
}

/// What is said to keep its digits does: the float reads back as the very number, whatever its size.
#[test]
fn a_whole_number_that_keeps_its_digits_comes_back_from_its_float() {
    let near = (0..200_u64).flat_map(|step| [9_007_199_254_740_992 - step, 9_007_199_254_740_992 + step, 999_999_999_999_999 - step]);
    let long = near.chain([4_111_111_111_111_111, 12_345_678_901_234_567, u64::MAX]);
    let mut kept = 0;
    for number in long {
        for zeros in 0..4 {
            let digits = format!("{number}{}", "0".repeat(zeros));
            if !loses_digits(&digits) {
                kept += 1;
                assert_eq!(digits.parse::<f64>().unwrap().to_string(), digits);
            }
        }
    }
    assert!(kept > 400, "{kept}");
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))), ..ProptestConfig::default() })]
    /// Two whole numbers that both keep their digits never share a float, near the limit and far past it.
    #[test]
    fn two_numbers_that_keep_their_digits_have_floats_of_their_own(first in 0_u64.., step in 1_u64..64, near in any::<bool>()) {
        let first = if near { 9_007_199_254_740_960 + first % 64 } else { first };
        let second = first.saturating_add(step);
        let (one, other) = (first.to_string(), second.to_string());
        if first != second && !loses_digits(&one) && !loses_digits(&other) {
            prop_assert_ne!(one.parse::<f64>().unwrap().to_bits(), other.parse::<f64>().unwrap().to_bits());
        }
        prop_assert_eq!(loses_digits(&one), first > 9_007_199_254_740_992 && one.trim_end_matches('0').len() > 15);
        prop_assert_eq!(loses_digits(&format!("-{one}.0")), loses_digits(&one));
    }
}
