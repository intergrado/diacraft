use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

use super::{Ticks, TimeUnit, exact, wide};

const UNITS: [(TimeUnit, u64); 6] = [
    (TimeUnit::Millisecond, 1_000),
    (TimeUnit::Second, 1_000_000),
    (TimeUnit::Minute, 60_000_000),
    (TimeUnit::Hour, 3_600_000_000),
    (TimeUnit::Day, 86_400_000_000),
    (TimeUnit::Year, 365 * 86_400_000_000),
];

#[test]
fn a_value_in_each_unit_is_whole_microseconds() {
    for (unit, ticks) in UNITS {
        assert_eq!(Ticks::of(1.0, unit), Ticks(ticks), "{unit:?}");
        assert_eq!(Ticks::of(2.5, unit), Ticks(ticks * 5 / 2), "{unit:?}");
        assert_eq!(Ticks(ticks).in_unit(unit), 1.0, "{unit:?}");
    }
}

#[test]
fn half_a_tick_rounds_away_from_zero() {
    // For these numbers a millionth of a second, times a million, is the number again.
    let of_ticks = |ticks: f64| Ticks::of(ticks / 1_000_000.0, TimeUnit::Second);
    assert_eq!(of_ticks(0.5), Ticks(1));
    assert_eq!(of_ticks(2.5), Ticks(3));
    assert_eq!(of_ticks(3.5), Ticks(4));
    assert_eq!(of_ticks(0.499), Ticks(0));
    assert_eq!(of_ticks(2.499), Ticks(2));
}

#[test]
fn what_is_no_time_is_none_and_what_is_too_long_is_the_longest() {
    for nothing in [0.0, -0.0, -1.0, f64::MIN, f64::NEG_INFINITY, f64::NAN] {
        assert_eq!(Ticks::of(nothing, TimeUnit::Year), Ticks::ZERO, "{nothing}");
    }
    for long in [100.0, 100.1, 1e300, f64::MAX, f64::INFINITY] {
        assert_eq!(Ticks::of(long, TimeUnit::Year), Ticks::MOST, "{long}");
    }
    assert_eq!(Ticks::of(36_500.0, TimeUnit::Day), Ticks::MOST);
    assert_eq!(Ticks::of(36_499.0, TimeUnit::Day), Ticks(36_499 * 86_400_000_000));
    const { assert!(Ticks::MOST.0 < 1 << 53, "every time is an exact float") };
}

#[test]
fn whole_minutes_come_back_as_they_were() {
    for minutes in (0_u32..=52_560_000).step_by(9_973).chain([1, 59, 60, 1_439, 52_560_000]) {
        let minutes = f64::from(minutes);
        assert_eq!(Ticks::of(minutes, TimeUnit::Minute).in_unit(TimeUnit::Minute), minutes);
    }
}

#[test]
fn a_later_time_stops_at_the_longest() {
    assert_eq!(Ticks(3).later(Ticks(4)), Ticks(7));
    assert_eq!(Ticks::MOST.later(Ticks(1)), Ticks::MOST);
    assert_eq!(Ticks(u64::MAX).later(Ticks(u64::MAX)), Ticks::MOST);
}

#[test]
fn whole_numbers_become_the_nearest_float() {
    assert_eq!(exact(0), 0.0);
    assert_eq!(exact((1 << 53) - 1), 9_007_199_254_740_991.0);
    assert_eq!(wide(1 << 100), 2.0_f64.powi(100));
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    /// Whatever the value, a time is one the clock has, no time that is longer in a person's unit is shorter on it, and a sum stays on it.
    #[test]
    fn every_value_gives_a_time_of_the_clock(value in prop::num::f64::ANY, other in -1e9..1e13, unit in 0..UNITS.len()) {
        let unit = UNITS[unit].0;
        let (time, far) = (Ticks::of(value, unit), Ticks::of(other, unit));
        prop_assert!(time <= Ticks::MOST && far <= Ticks::MOST);
        prop_assert!(time.later(far) <= Ticks::MOST && time.later(far) >= time.max(far));
        prop_assert!(value.is_nan() || (value <= other || time >= far) && (value >= other || time <= far));
    }
}
