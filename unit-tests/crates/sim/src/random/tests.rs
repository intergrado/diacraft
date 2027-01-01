mod draws;

use super::{Draws, Use, between, triangular};
use crate::test_support::minutes;
use crate::{Distribution, NodeId, Ticks, TimeUnit, Timing};

#[test]
fn a_seed_gives_the_same_numbers_each_time_and_each_use_has_its_own() {
    let (mut one, mut same, mut other) = (Draws::new(42, 2), Draws::new(42, 2), Draws::new(43, 2));
    let uses = [Use::Interval, Use::Time, Use::Choice];
    let mut first = Vec::new();
    for node in [NodeId(0), NodeId(1)] {
        for what in uses {
            let share = one.share(node, what);
            assert!((0.0..1.0).contains(&share));
            assert_eq!(same.share(node, what), share);
            assert_ne!(other.share(node, what), share);
            assert!(!first.contains(&share));
            first.push(share);
        }
    }
    assert_ne!(one.share(NodeId(0), Use::Time), first[1]);
    assert_eq!(one.share(NodeId(9), Use::Time), 0.0);
    assert_eq!(one.time(NodeId(9), Use::Time, &minutes(2.0)), Ticks::ZERO);
}

/// Numbers that another program worked out, so that a build that draws others is seen.
#[test]
fn the_numbers_of_a_seed_never_change() {
    let mut draws = Draws::new(1, 5);
    for wanted in [0.693_512_139_010_229_2, 0.971_766_839_855_231_3, 0.426_568_811_584_797_3, 0.806_207_308_437_003_2] {
        assert_eq!(draws.share(NodeId(0), Use::Interval), wanted);
    }
    assert_eq!(draws.share(NodeId(1), Use::Time), 0.367_404_059_777_315_3);
    assert_eq!(draws.share(NodeId(2), Use::Choice), 0.457_053_920_002_955_86);
}

/// A draw at one element leaves the draws of all others as they were.
#[test]
fn a_stream_does_not_move_when_another_is_drawn_from() {
    let (mut one, mut two) = (Draws::new(1, 3), Draws::new(1, 3));
    for _ in 0..10 {
        one.share(NodeId(0), Use::Time);
    }
    assert_eq!(one.share(NodeId(0), Use::Choice), two.share(NodeId(0), Use::Choice));
    assert_eq!(one.share(NodeId(2), Use::Time), two.share(NodeId(2), Use::Time));
}

#[test]
fn a_constant_time_is_that_time() {
    let mut draws = Draws::new(1, 1);
    assert_eq!(draws.time(NodeId(0), Use::Time, &minutes(2.0)), Ticks(120_000_000));
    let drawn = Timing { draw: Distribution::Uniform { min: 1.0, max: 1.0 }, unit: TimeUnit::Minute };
    assert_eq!(draws.time(NodeId(0), Use::Time, &drawn), Ticks(60_000_000));
}

/// A run with constant times draws the same choices as one without times.
#[test]
fn a_constant_takes_no_number_from_its_stream() {
    let (mut one, mut two) = (Draws::new(1, 1), Draws::new(1, 1));
    one.time(NodeId(0), Use::Time, &minutes(2.0));
    assert_eq!(one, two);
    one.time(NodeId(0), Use::Time, &uniform(1.0, 2.0));
    assert_ne!(one, two);
    two.share(NodeId(0), Use::Time);
    assert_eq!(one, two);
}

#[test]
fn the_times_of_a_seed_never_change() {
    let mut draws = Draws::new(1, 5);
    let mut at = Ticks::ZERO;
    for wanted in [416_107_283, 999_167_387, 1_255_108_674, 1_738_833_059] {
        at = at.later(draws.time(NodeId(0), Use::Interval, &uniform(0.0, 10.0)));
        assert_eq!(at, Ticks(wanted));
    }
    for wanted in [1_040_884_872, 1_618_929_132, 1_574_408_686, 1_026_943_546, 873_629_974] {
        assert_eq!(draws.time(NodeId(1), Use::Time, &uniform(10.0, 30.0)), Ticks(wanted));
    }
}

#[test]
fn a_time_below_zero_is_none_and_one_past_a_hundred_years_is_a_hundred_years() {
    let mut draws = Draws::new(42, 1);
    let mut time = |mean: f64| {
        let timing = Timing { draw: Distribution::Normal { mean, deviation: 1.0 }, unit: TimeUnit::Day };
        draws.time(NodeId(0), Use::Time, &timing)
    };
    for _ in 0..100 {
        assert_eq!(time(-100.0), Ticks::ZERO);
        assert_eq!(time(1e6), Ticks::MOST);
        assert!((Ticks::of(80.0, TimeUnit::Day)..Ticks::of(120.0, TimeUnit::Day)).contains(&time(100.0)));
    }
}

#[test]
fn a_share_of_the_way_never_leaves_its_ends() {
    assert_eq!(between(10.0, 30.0, 0.25), 15.0);
    assert_eq!(between(30.0, 10.0, 0.25), 25.0);
    assert_eq!(between(0.1, 0.1, 0.7), 0.1);
    assert_eq!(between(f64::MIN, f64::MAX, 0.5), 0.0);
    // The difference of these two is past the largest float.
    let huge = 2.0_f64.powi(1_023);
    assert_eq!(between(-huge, huge, 0.75), huge / 2.0);
    // Three quarters of the largest float need one digit more than a float has, so the last one is rounded.
    assert!((between(f64::MIN, f64::MAX, 0.75) / (f64::MAX / 2.0) - 1.0).abs() <= f64::EPSILON);
    let last = 1.0 - f64::EPSILON / 2.0;
    for (from, to) in [(0.1, 0.3), (-7.3, 1e-9), (1e16, 1e16 + 2.0), (-1e300, 3.0)] {
        assert!((from..=to).contains(&between(from, to, last)));
        assert!((from..=to).contains(&between(to, from, last)));
    }
}

/// Up to the mode by one square root, past it by the other.
#[test]
fn a_triangular_draw_is_measured_from_the_nearer_end() {
    // The mode 20 has the share 15 / 55 on its left.
    let cases = [(0.0, 5.0), (0.1, 5.0 + (0.1 * 55.0 * 15.0_f64).sqrt()), (15.0 / 55.0, 20.0), (0.9, 60.0 - (0.1 * 55.0 * 40.0_f64).sqrt())];
    for (share, wanted) in cases {
        let value = triangular(5.0, 20.0, 60.0, share);
        assert!((value - wanted).abs() < 1e-12, "{share}: {value}");
    }
    assert_eq!(triangular(2.0, 2.0, 2.0, 0.4), 2.0);
    assert_eq!(triangular(2.0, 2.0, 6.0, 0.0), 2.0);
    assert_eq!(triangular(2.0, 6.0, 6.0, 0.25), 4.0);
}

fn uniform(min: f64, max: f64) -> Timing {
    Timing { draw: Distribution::Uniform { min, max }, unit: TimeUnit::Minute }
}
