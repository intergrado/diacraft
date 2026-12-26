use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

use super::*;

fn span(value: f64, unit: TimeUnit) -> Option<Span> {
    Some(Span { value, unit })
}

#[test]
fn a_duration_is_given_in_the_largest_unit_in_which_it_is_whole() {
    let rows = [
        ("P1DT12H", span(36.0, TimeUnit::Hour)),
        ("P2D", span(2.0, TimeUnit::Day)),
        ("P1M", span(30.0, TimeUnit::Day)),
        ("P1Y", span(365.0, TimeUnit::Day)),
        ("P1Y2M3DT4H5M6S", span(36_993_906.0, TimeUnit::Second)),
        ("PT90M", span(90.0, TimeUnit::Minute)),
        ("PT0.25S", span(250.0, TimeUnit::Millisecond)),
        ("PT0.0005S", span(0.5, TimeUnit::Millisecond)),
        ("PT1.50S", span(1_500.0, TimeUnit::Millisecond)),
        ("PT0S", span(0.0, TimeUnit::Day)),
        ("-PT0S", span(0.0, TimeUnit::Day)),
        (" PT60S ", span(1.0, TimeUnit::Minute)),
        ("P00000000000000000000001D", span(1.0, TimeUnit::Day)),
    ];
    for (text, expected) in rows {
        assert_eq!(read(text), expected, "{text}");
    }
}

#[test]
fn what_is_no_duration_is_none() {
    let none = [
        "",
        "P",
        "PT",
        "P1DT",
        "1D",
        "P1",
        "PD",
        "P1H",
        "PT1D",
        "P1D1Y",
        "P1M1Y",
        "PT1S1M",
        "P1D2D",
        "P1.5D",
        "PT1.5M",
        "PT1.S",
        "PT.5S",
        "PT1.5.5S",
        "-PT5M",
        "-P1D",
        "+P1D",
        "P-1D",
        "P1W",
        "p1d",
        "PT1s",
        "P1 D",
        "PT1HT1M",
        "5 min",
        "P36501D",
        "P101Y",
        "PT3153600000.1S",
        "P\u{661}D",
    ];
    for text in none {
        assert_eq!(read(text), None, "{text}");
    }
}

#[test]
fn a_duration_is_written_in_one_form() {
    let rows = [
        (1.5, TimeUnit::Day, "P1DT12H"),
        (0.0, TimeUnit::Hour, "PT0S"),
        (90.0, TimeUnit::Minute, "PT1H30M"),
        (86_400.0, TimeUnit::Second, "P1D"),
        (250.0, TimeUnit::Millisecond, "PT0.25S"),
        (61_001.0, TimeUnit::Millisecond, "PT1M1.001S"),
        (0.1, TimeUnit::Year, "P36DT12H"),
        (0.5, TimeUnit::Millisecond, "PT0.0005S"),
        (100.0, TimeUnit::Year, "P36500D"),
        (2.0, TimeUnit::Hour, "PT2H"),
        (86_401.0, TimeUnit::Second, "P1DT1S"),
    ];
    for (value, unit, text) in rows {
        assert_eq!(write(Span { value, unit }).as_deref(), Some(text));
    }
    for value in [-1.0, f64::NAN, 36_501.0] {
        assert_eq!(write(Span { value, unit: TimeUnit::Day }), None);
    }
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))), ..ProptestConfig::default() })]
    #[test]
    fn a_duration_written_and_read_again_is_the_same_time(value in 0.0..36_500.0_f64, whole in any::<bool>(), at in 0_usize..5) {
        let unit = [TimeUnit::Millisecond, TimeUnit::Second, TimeUnit::Minute, TimeUnit::Hour, TimeUnit::Day][at];
        let text = write(Span { value: if whole { value.floor() } else { value }, unit }).unwrap();
        let again = read(&text).unwrap();
        // Up to a hundredth of a nanosecond the text is the same, and a whole number loses nothing at all.
        if whole {
            prop_assert_eq!(write(again), Some(text));
        } else {
            let milliseconds = |span: Span| crate::unit::converted(span.value, span.unit, TimeUnit::Millisecond);
            let apart = (milliseconds(again) - milliseconds(Span { value, unit })).abs();
            prop_assert!(apart <= 1e-9 * value.max(1.0) * 1e6);
        }
    }

    #[test]
    fn no_text_stops_the_reader(text in "[-P0-9YMDTHS.]{0,40}") {
        if let Some(span) = read(&text) {
            prop_assert!(span.fault().is_none(), "{text}: {span:?}");
        }
    }
}
