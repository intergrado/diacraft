use super::{count, percent};

#[test]
fn a_count_has_a_comma_after_each_three_digits() {
    for (n, words) in [(0_u64, "0"), (999, "999"), (1_000, "1,000"), (36_500, "36,500"), (1_000_000_000, "1,000,000,000")] {
        assert_eq!(count(n), words);
    }
    assert_eq!(count(5_000_usize), "5,000");
}

#[test]
fn a_share_is_a_percentage_with_the_decimals_it_needs() {
    for (share, words) in [
        (0.0, "0 %"),
        (-0.0, "0 %"),
        (1.2, "120 %"),
        (0.7 + 0.2 + 0.2, "110 %"),
        (0.9, "90 %"),
        (0.995, "99.5 %"),
        (1.0 / 3.0, "33.3333333 %"),
        (1.000_000_002, "100.0000002 %"),
        (12_345.675, "1,234,567.5 %"),
        (1e300, "over 100,000,000 %"),
    ] {
        assert_eq!(percent(share), words, "{share}");
    }
}
