use std::f64::consts::{FRAC_PI_2, PI, TAU};

use kurbo::{Point, Vec2};

use super::super::side::Arc;
use super::*;

/// An arc of the unit circle from `from` degrees by `sweep` degrees.
fn arc(from: f64, sweep: f64) -> Arc {
    let (u, v) = (Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0));
    Arc { center: Point::ORIGIN, u, v, start: from.to_radians(), sweep: sweep.to_radians() }
}

#[test]
fn a_line_has_a_step_more_than_the_amount_and_three_at_least() {
    assert_eq!([0, 1, 2, 3, 5, 25].map(of_line), [3, 3, 3, 4, 6, 26]);
}

#[test]
fn a_quarter_circle_has_as_many_steps_as_the_amount() {
    assert_eq!(of_arc(5, &arc(0.0, 90.0)), 5);
    assert_eq!(of_arc(5, &arc(90.0, -90.0)), 5, "either way round");
    assert_eq!(of_arc(5, &arc(180.0, 90.0)), 5, "an arc is not the corner of a box");
    assert_eq!(of_arc(25, &arc(0.0, 90.0)), 25);
}

#[test]
fn a_half_circle_has_two_steps_less_than_twice_the_amount_and_four_except_the_left_half() {
    for from in [0.0, 180.0, 270.0] {
        assert_eq!(of_arc(5, &arc(from, 180.0)), 12, "from {from}");
    }
    assert_eq!(of_arc(5, &arc(90.0, 180.0)), 13, "the left half");
    assert_eq!(of_arc(5, &arc(270.0, -180.0)), 13, "the left half the other way");
}

#[test]
fn an_arc_under_30_degrees_or_over_180_counts_its_whole_number_as_it_stands() {
    // 27 x 20 / 90 = 6, less 1.
    assert_eq!(of_arc(25, &arc(0.0, 20.0)), 5);
    // 27 x 30 / 90 = 9 counts as 8 from 30 degrees on, less 1.
    assert_eq!(of_arc(25, &arc(0.0, 30.0)), 7);
    // 6 x 240 / 90 = 16 and 6 x 300 / 90 = 20, each less 1.
    assert_eq!([of_arc(4, &arc(0.0, 240.0)), of_arc(4, &arc(0.0, 300.0))], [15, 19]);
    assert_eq!(of_arc(25, &arc(0.0, 360.0)), 107);
}

#[test]
fn a_number_that_is_not_whole_is_cut_down() {
    // 7 x 135 / 90 = 10.5, cut to 10, less 1.
    assert_eq!(of_arc(5, &arc(0.0, 135.0)), 9);
    // 3 x 45 / 90 = 1.5: under the least.
    assert_eq!(of_arc(1, &arc(0.0, 45.0)), 3);
}

#[test]
fn a_corner_has_as_many_steps_as_the_amount_and_the_lower_left_one_a_step_more() {
    assert_eq!(of_corner(5, &arc(0.0, 90.0), false), 5);
    assert_eq!(of_corner(5, &arc(90.0, 90.0), false), 5);
    assert_eq!(of_corner(5, &arc(180.0, 90.0), false), 6);
    assert_eq!(of_corner(5, &arc(270.0, -90.0), false), 6, "the same quarter the other way");
    assert_eq!(of_corner(5, &arc(270.0, 90.0), false), 5);
    for from in [0.0, 90.0, 180.0, 270.0] {
        assert_eq!(of_corner(5, &arc(from, 90.0), true), 6, "a box as drawn, corner from {from}");
    }
}

#[test]
fn a_turn_that_is_no_number_has_three_steps() {
    for sweep in [0.0, -0.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(of_turn(25, sweep, false), 3, "{sweep}");
    }
    assert_eq!(of_turn(25, 1.0e300, false), 107, "no more than once round");
    assert_eq!([of_turn(0, FRAC_PI_2, false), of_turn(5, PI, false), of_turn(0, TAU, false)], [3, 12, 7]);
}

#[test]
fn a_whole_ellipse_has_4_times_the_amount_and_7_steps() {
    assert_eq!([0, 5, 25].map(of_ellipse), [7, 27, 107]);
}

#[test]
fn a_nurbs_and_a_spline_count_by_their_degree_and_spans_and_control_points() {
    assert_eq!([of_nurbs(5, 3, 1), of_nurbs(5, 3, 3), of_nurbs(5, 1, 1), of_nurbs(0, 1, 1)], [8, 14, 6, 3]);
    assert_eq!(of_nurbs(5, 2, 0), 7, "a curve with no span counts as one");
    assert_eq!(of_nurbs(25, 3, usize::MAX), usize::MAX);
    assert_eq!([of_spline(5, 4), of_spline(5, 6), of_spline(0, 0)], [8, 10, 3]);
}
