use super::*;

#[test]
fn a_factor_is_the_new_length_over_the_old_and_none_for_a_length_that_is_not_there() {
    assert_eq!(factor(2.0, 3.0), Some(1.5));
    assert_eq!(factor(-2.0, 1.0), Some(-0.5));
    assert_eq!(factor(0.0, 3.0), None);
    assert_eq!(factor(1.0e-12, 3.0), None);
    assert_eq!(factor(f64::NAN, 3.0), None);
    assert_eq!(factor(2.0, f64::INFINITY), None);
}

#[test]
fn a_stretch_gives_a_shape_the_lengths_it_gives_its_own_axes() {
    let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1e-12 && (a.1 - b.1).abs() < 1e-12;
    assert!(near(size_factors(0.0, 2.0, 3.0), (2.0, 3.0)), "not turned");
    assert!(near(size_factors(std::f64::consts::FRAC_PI_2, 2.0, 3.0), (3.0, 2.0)), "a quarter turn swaps the axes");
    assert!(near(size_factors(std::f64::consts::PI, 2.0, 3.0), (2.0, 3.0)), "a half turn does not");
    for angle in [0.3, 1.0, -2.0, 4.0] {
        assert!(near(size_factors(angle, 1.5, 1.5), (1.5, 1.5)), "the same stretch on both axes scales a shape by it at any angle: {angle}");
    }
    // At 45 degrees along both of the shape's axes the lengths are the mean square of the two.
    let (a, b) = size_factors(std::f64::consts::FRAC_PI_4, 2.0, 4.0);
    assert!((a - (10.0_f64).sqrt()).abs() < 1e-12 && (b - (10.0_f64).sqrt()).abs() < 1e-12, "{a} {b}");
}

#[test]
fn the_locks_of_a_shape_say_which_axes_are_sized_and_which_shapes_are_left_alone() {
    // A shape: no lock sizes both axes; one size lock keeps that axis; the aspect lock alone keeps the proportions; both size locks, or one with the aspect lock, leave it alone.
    assert_eq!(sizing(false, false, false, false), Sizing::Both);
    assert_eq!(sizing(false, true, false, false), Sizing::KeepsWidth);
    assert_eq!(sizing(false, false, true, false), Sizing::KeepsHeight);
    assert_eq!(sizing(false, false, false, true), Sizing::Proportional);
    for (width, height, aspect) in [(true, true, false), (true, true, true), (true, false, true), (false, true, true)] {
        assert_eq!(sizing(false, width, height, aspect), Sizing::Alone, "LockWidth {width}, LockHeight {height}, LockAspect {aspect}");
    }
    // A line: either size lock leaves it alone, and the aspect lock is not read.
    for aspect in [false, true] {
        assert_eq!(sizing(true, false, false, aspect), Sizing::Both, "LockAspect {aspect}");
        for (width, height) in [(true, false), (false, true), (true, true)] {
            assert_eq!(sizing(true, width, height, aspect), Sizing::Alone, "LockWidth {width}, LockHeight {height}, LockAspect {aspect}");
        }
    }
}

#[test]
fn a_kept_axis_has_the_factor_one_and_a_proportional_shape_the_mean_of_the_two() {
    assert_eq!(held_factors(Sizing::Both, (2.0, 3.0)), (2.0, 3.0));
    assert_eq!(held_factors(Sizing::KeepsHeight, (2.0, 3.0)), (2.0, 1.0));
    assert_eq!(held_factors(Sizing::KeepsWidth, (2.0, 3.0)), (1.0, 3.0));
    let (a, b) = held_factors(Sizing::Proportional, (4.0, 1.0));
    assert!((a - 2.0).abs() < 1e-12 && (b - 2.0).abs() < 1e-12, "{a} {b}");
}

#[test]
fn a_coordinate_is_carried_from_the_old_low_edge_to_the_new_one_by_the_scale() {
    assert_eq!(carry(3.0, 1.0, 10.0, 2.0), 14.0);
    assert_eq!(carry(1.0, 1.0, 10.0, 2.0), 10.0, "the low edge goes to the new low edge");
    assert_eq!(carry(5.0, 1.0, 1.0, 0.5), 3.0);
}

#[test]
fn a_member_keeps_its_size_when_its_own_mode_is_1_and_for_no_other_number() {
    assert!(keeps_size(1.0));
    for mode in [0.0, 2.0, 3.0, -1.0, 255.0, f64::NAN, f64::INFINITY] {
        assert!(!keeps_size(mode), "{mode}");
    }
}

#[test]
fn a_member_that_keeps_its_size_has_the_factor_one_on_both_axes_whatever_its_angle() {
    for angle in [0.0, 0.7, std::f64::consts::FRAC_PI_2] {
        assert_eq!(member_factors(true, angle, (2.0, 3.0)), (1.0, 1.0), "{angle}");
        assert_eq!(member_factors(false, angle, (2.0, 3.0)), size_factors(angle, 2.0, 3.0), "{angle}");
    }
}
