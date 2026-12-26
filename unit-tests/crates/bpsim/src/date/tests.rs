use jiff::civil::date;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

use super::*;

#[test]
fn a_date_is_read_in_its_zone_and_written_in_utc() {
    let rows = [
        ("2026-01-05T08:00:00Z", "2026-01-05T08:00:00Z"),
        ("2026-01-05T08:00:00", "2026-01-05T08:00:00Z"),
        ("2026-01-05T08:00:00+02:00", "2026-01-05T06:00:00Z"),
        ("2026-01-05T23:30:00-01:00", "2026-01-06T00:30:00Z"),
        ("2024-02-28T24:00:00Z", "2024-02-29T00:00:00Z"),
        ("2026-01-05T08:00:00.2500Z", "2026-01-05T08:00:00.25Z"),
        (" 2026-01-05T08:00:00.000000001Z\n", "2026-01-05T08:00:00.000000001Z"),
        ("0044-03-15T12:00:00+14:00", "0044-03-14T22:00:00Z"),
        ("-0044-03-15T12:00:00Z", "-0044-03-15T12:00:00Z"),
    ];
    for (text, written) in rows {
        assert_eq!(read(text).map(write).as_deref(), Some(written), "{text}");
    }
}

#[test]
fn what_is_no_date_with_a_time_is_none() {
    let none = [
        "",
        "T",
        "2026-01-05",
        "2026-01-05T",
        "08:00:00",
        "2026-02-29T00:00:00Z",
        "2026-13-01T00:00:00Z",
        "2026-1-05T08:00:00Z",
        "26-01-05T08:00:00Z",
        "2026-01-05T8:00:00Z",
        "2026-01-05T08:00Z",
        "2026-01-05T08:00:60Z",
        "2026-01-05T24:00:01Z",
        "2026-01-05T08:00:00.Z",
        "2026-01-05T08:00:00.0000000001Z",
        "2026-01-05T08:00:00+15:00",
        "2026-01-05T08:00:00+02:60",
        "2026-01-05T08:00:00+0200",
        "2026-01-05T08:00:00ZZ",
        "2026-01-05T08:00:00:00Z",
        "12026-01-05T08:00:00Z",
        "9999-12-31T24:00:00Z",
        "2026-01-05 08:00:00Z",
        "--2026-01-05T08:00:00Z",
    ];
    for text in none {
        assert_eq!(read(text), None, "{text}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))), ..ProptestConfig::default() })]
    #[test]
    fn a_date_written_and_read_again_is_the_same(year in -9999_i16..=9999, month in 1_i8..=12, day in 1_i8..=28, second in 0_i32..86_400, nanosecond in 0_i32..1_000_000_000) {
        let hour = i8::try_from(second / 3_600).unwrap();
        let at = date(year, month, day).at(hour, i8::try_from(second / 60 % 60).unwrap(), i8::try_from(second % 60).unwrap(), nanosecond);
        prop_assert_eq!(read(&write(at)), Some(at));
    }

    #[test]
    fn no_text_stops_the_reader(text in "[-+0-9T:.Z]{0,40}") {
        let _ = read(&text);
    }
}
