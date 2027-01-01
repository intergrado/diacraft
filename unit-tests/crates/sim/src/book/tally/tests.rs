use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

use super::Tally;
use crate::results::Spread;
use crate::time::{Ticks, TimeUnit, exact, wide};

#[test]
fn waits_of_0_and_59_minutes_give_the_figures_of_the_example() {
    let spread = of(&[Ticks::ZERO, Ticks::of(59.0, TimeUnit::Minute)]).spread();
    let minute = exact(TimeUnit::Minute.ticks());
    assert_eq!((spread.count, spread.least, spread.most), (2, Ticks::ZERO, Ticks::of(59.0, TimeUnit::Minute)));
    assert_eq!(spread.total, u128::from(Ticks::of(59.0, TimeUnit::Minute).0));
    assert_eq!((spread.average / minute, spread.deviation / minute), (29.5, 29.5));
}

#[test]
fn one_time_is_every_figure_of_itself() {
    let spread = of(&[Ticks(7)]).spread();
    assert_eq!(spread, Spread { count: 1, least: Ticks(7), most: Ticks(7), total: 7, average: 7.0, deviation: 0.0 });
}

#[test]
fn without_a_time_every_figure_is_nothing() {
    assert_eq!(Tally::default().spread(), Spread::default());
    // A first time of no length is a figure all the same.
    assert_eq!(of(&[Ticks::ZERO]).spread().count, 1);
}

#[test]
fn two_times_a_tick_apart_near_100_years_give_half_a_tick() {
    let spread = of(&[Ticks(Ticks::MOST.0 - 1), Ticks::MOST]).spread();
    assert_eq!((spread.deviation, spread.average), (0.5, exact(Ticks::MOST.0 - 1) + 0.5));
}

#[test]
fn twenty_million_of_the_longest_time_fit_the_sums() {
    let all = times(Ticks::MOST, 20_000_000);
    let spread = all.spread();
    assert_eq!((spread.count, spread.least, spread.most), (20_000_000, Ticks::MOST, Ticks::MOST));
    assert_eq!(spread.total, u128::from(Ticks::MOST.0) * 20_000_000);
    assert_eq!((spread.average, spread.deviation), (exact(Ticks::MOST.0), 0.0));
    // There is room for one more.
    let mut more = all;
    more.add(Ticks::MOST);
    assert_eq!(more.spread().count, 20_000_001);
}

#[test]
fn a_time_that_the_sums_have_no_room_for_is_not_counted() {
    let mut full = of(&[Ticks(1)]);
    full.squares = u128::MAX - 1;
    let before = full;
    full.add(Ticks(2));
    assert_eq!(full, before, "its square does not fit");
    full.add(Ticks(1));
    assert_eq!((full.count, full.squares), (2, u128::MAX), "its square fits");
    for mut tally in [Tally { sum: u128::MAX, ..before }, Tally { count: u64::MAX, ..before }] {
        let before = tally;
        tally.add(Ticks(1));
        assert_eq!(tally, before);
    }
}

/// The tally of `times`, added one by one.
fn of(times: &[Ticks]) -> Tally {
    let mut tally = Tally::default();
    for time in times {
        tally.add(*time);
    }
    tally
}

/// The tally of `count` times `value`, made by putting tallies together and not by adding so many.
fn times(value: Ticks, count: u64) -> Tally {
    let (mut doubled, mut all, mut left) = (of(&[value]), Tally::default(), count);
    while left > 0 {
        if left % 2 == 1 {
            all = both(&all, &doubled);
        }
        left /= 2;
        // One doubling more than is used would pass what a sum holds.
        if left > 0 {
            doubled = both(&doubled, &doubled);
        }
    }
    all
}

/// The tally that the times of `a` and those of `b` give together.
fn both(a: &Tally, b: &Tally) -> Tally {
    if a.count == 0 {
        return *b;
    }
    Tally {
        count: a.count.checked_add(b.count).unwrap(),
        least: a.least.min(b.least),
        most: a.most.max(b.most),
        sum: a.sum.checked_add(b.sum).unwrap(),
        squares: a.squares.checked_add(b.squares).unwrap(),
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    /// The figures of small whole numbers are those of the fractions that they are: with `n` numbers, the squared deviation is
    /// `(n * sum of squares - sum * sum) / (n * n)`.
    #[test]
    fn the_figures_are_those_of_exact_fractions(values in prop::collection::vec(0_u64..1_000, 1..40)) {
        let spread = of(&values.iter().map(|value| Ticks(*value)).collect::<Vec<_>>()).spread();
        let n = u128::try_from(values.len()).unwrap();
        let sum: u128 = values.iter().map(|value| u128::from(*value)).sum();
        let squares: u128 = values.iter().map(|value| u128::from(*value).pow(2)).sum();
        let average = wide(sum) / wide(n);
        let deviation = (wide(n * squares - sum * sum) / wide(n * n)).sqrt();
        prop_assert_eq!((spread.count, spread.total), (u64::try_from(values.len()).unwrap(), sum));
        prop_assert_eq!(spread.least, Ticks(*values.iter().min().unwrap()));
        prop_assert_eq!(spread.most, Ticks(*values.iter().max().unwrap()));
        prop_assert!((spread.average - average).abs() <= 1e-12 * (1.0 + average), "{} {average}", spread.average);
        prop_assert!((spread.deviation - deviation).abs() <= 1e-9 * (1.0 + deviation), "{} {deviation}", spread.deviation);
    }
}
