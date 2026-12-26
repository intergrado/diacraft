use super::{Numbers, Refused, hundredths, written};

#[test]
fn a_number_is_digits_with_at_most_two_decimals() {
    for (word, value) in [("1", 100), ("10.5", 1_050), (".1", 10), ("0.05", 5), ("007", 700)] {
        assert_eq!(hundredths(word), Ok(value), "{word}");
    }
    for word in ["", ".", "1.", "1.234", "-1", "1e3", "x", "1.2.3", "+1"] {
        assert_eq!(hundredths(word), Err(Refused::NotANumber), "{word}");
    }
    for word in ["1000000000.01", "99999999999999999999"] {
        assert_eq!(hundredths(word), Err(Refused::TooLarge), "{word}");
    }
    assert_eq!(hundredths("1000000000"), Ok(100_000_000_000));
}

#[test]
fn a_number_is_written_with_no_zero_decimal() {
    for (number, shown) in [(100, "1"), (110, "1.1"), (105, "1.05"), (2_000, "20")] {
        assert_eq!(written(number), shown);
    }
}

#[test]
fn a_sum_does_not_drift_and_the_count_stays_in_its_range() {
    let mut numbers = Numbers::default();
    numbers.show(Some(100), Some(10));
    let taken: Vec<_> = (0..11).map(|_| numbers.count()).collect();
    assert_eq!(taken.last(), Some(&Ok(Some(200))));
    numbers.show(Some(100_000_000_000), Some(100_000_000_000));
    assert_eq!(numbers.count(), Ok(Some(100_000_000_000)));
    for _ in 0..10_000 {
        assert_eq!(numbers.count(), Err(Refused::TooLarge));
    }
    numbers.hide();
    assert_eq!(numbers.count(), Ok(None));
}
