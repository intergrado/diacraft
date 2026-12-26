use super::{drawn, mean};
use crate::Point;

fn points(of: &[(f64, f64)]) -> Vec<Point> {
    of.iter().map(|&(value, share)| Point { share, value }).collect()
}

/// Whether two numbers are equal but for their last digits.
fn near(one: f64, other: f64) -> bool {
    (one - other).abs() < 1e-12
}

#[test]
fn points_are_put_in_order_of_value_and_a_draw_lies_on_the_line_between_two() {
    let points = points(&[(10.0, 0.2), (30.0, 0.3), (20.0, 0.5)]);
    for (share, wanted) in [(0.1, 10.0), (0.2, 10.0), (0.45, 15.0), (0.7, 20.0), (0.85, 25.0)] {
        let value = drawn(&points, true, share);
        assert!(near(value, wanted), "{share}: {value}");
    }
    assert_eq!(drawn(&points, false, 0.45), 20.0);
}

#[test]
fn a_draw_is_one_of_the_points_by_its_share() {
    let points = points(&[(10.0, 0.2), (30.0, 0.3), (20.0, 0.5)]);
    for (share, wanted) in [(0.0, 10.0), (0.199, 10.0), (0.2, 20.0), (0.699, 20.0), (0.701, 30.0), (1.0 - f64::EPSILON / 2.0, 30.0)] {
        assert_eq!(drawn(&points, false, share), wanted, "{share}");
    }
}

/// The shares may miss 1 by 0.001 in all.
#[test]
fn shares_that_miss_1_are_divided_by_their_sum() {
    let last = 1.0 - f64::EPSILON / 2.0;
    for whole in [0.999, 1.001] {
        let points = points(&[(10.0, whole / 2.0), (20.0, whole / 2.0)]);
        assert_eq!(drawn(&points, false, 0.4999), 10.0);
        assert_eq!(drawn(&points, false, 0.5001), 20.0);
        assert_eq!(drawn(&points, false, last), 20.0);
        assert!(near(drawn(&points, true, 0.75), 15.0));
        assert!(near(drawn(&points, true, last), 20.0));
        assert!(near(mean(&points, false), 15.0));
    }
}

#[test]
fn a_point_without_a_share_is_never_drawn() {
    let points = points(&[(1.0, 0.0), (5.0, 0.1), (6.0, 0.2), (7.0, 0.7), (9.0, 0.0)]);
    for (share, wanted) in [(0.0, 5.0), (0.05, 5.0), (1.0 - f64::EPSILON / 2.0, 7.0)] {
        assert_eq!(drawn(&points, false, share), wanted, "{share}");
    }
    assert!(near(drawn(&points, true, 1.0 - f64::EPSILON / 2.0), 7.0));
}

/// Two values with nothing between them: the one without a share ends the gap.
#[test]
fn a_point_without_a_share_begins_the_next_line() {
    let points = points(&[(0.0, 0.0), (10.0, 0.5), (90.0, 0.0), (100.0, 0.5)]);
    for (share, wanted) in [(0.0, 0.0), (0.25, 5.0), (0.5, 10.0), (0.75, 95.0)] {
        let value = drawn(&points, true, share);
        assert!(near(value, wanted), "{share}: {value}");
    }
}

#[test]
fn one_point_is_always_that_point_and_none_is_nothing() {
    for line in [true, false] {
        assert_eq!(drawn(&points(&[(4.0, 1.0)]), line, 0.9), 4.0);
        assert_eq!(mean(&points(&[(4.0, 1.0)]), line), 4.0);
        assert_eq!(drawn(&[], line, 0.9), 0.0);
        assert_eq!(mean(&[], line), 0.0);
    }
}

/// The points: 0.2 at 10, then 0.5 on the way from 10 to 20 and 0.3 on the way from 20 to 30.
#[test]
fn the_mean_goes_by_the_middle_of_each_line() {
    let points = points(&[(10.0, 0.2), (30.0, 0.3), (20.0, 0.5)]);
    assert!(near(mean(&points, true), 0.2 * 10.0 + 0.5 * 15.0 + 0.3 * 25.0));
    assert!(near(mean(&points, false), 0.2 * 10.0 + 0.5 * 20.0 + 0.3 * 30.0));
}
