use std::f64::consts::FRAC_PI_2;

use kurbo::{Arc, Point, Shape as _, Vec2};

use super::*;

/// The quarter of the ellipse with half-axes 4 and 2 about (6, 4), from (2, 4) to (6, 6), as cubics that leave it by less than 1E-7.
fn quarter(shift: (f64, f64)) -> Curves {
    let arc = Arc::new((6.0 + shift.0, 4.0 + shift.1), Vec2::new(4.0, 2.0), std::f64::consts::PI, -FRAC_PI_2, 0.0);
    Curves::of(&[arc.to_path(1.0e-9)]).unwrap()
}

/// How far (`x`, `y`) is off the ellipse, as a share of its half-axes.
fn off((x, y): P) -> f64 {
    (((x - 6.0) / 4.0).hypot((y - 4.0) / 2.0) - 1.0).abs()
}

#[test]
fn a_place_on_an_arc_is_on_the_arc_and_stays_at_its_share_when_the_arc_moves() {
    let still = quarter((0.0, 0.0));
    let (place, along, piece) = still.nearest((3.6, 5.6)).unwrap();
    assert!(off(place) < 1.0e-6 && (place.0 - 3.6).hypot(place.1 - 5.6) < 1.0e-6, "{place:?}");
    let again = still.at(along, piece).unwrap();
    assert!((again.0 - place.0).hypot(again.1 - place.1) < 1.0e-10, "{again:?} for {place:?}");
    let moved = quarter((0.5, 0.25)).at(along, piece).unwrap();
    assert!((moved.0 - place.0 - 0.5).hypot(moved.1 - place.1 - 0.25) < 1.0e-10, "{moved:?} for {place:?}");
}

#[test]
fn a_place_along_is_held_between_the_ends() {
    let still = quarter((0.0, 0.0));
    let near = |a: P, b: Point| (a.0 - b.x).hypot(a.1 - b.y) < 1.0e-9;
    assert!(near(still.at(-1.0, None::<usize>).unwrap(), Point::new(2.0, 4.0)));
    assert!(near(still.at(f64::NAN, None::<usize>).unwrap(), Point::new(2.0, 4.0)));
    assert!(near(still.at(1.0e9, None::<usize>).unwrap(), Point::new(6.0, 6.0)));
}

#[test]
fn no_path_has_no_curves() {
    assert_eq!(Curves::of(&[]), None);
    assert_eq!(Curves::of(&[BezPath::new()]), None);
}

/// Many cubics that begin at `at` and are as large as it is.
fn many_cubics(at: f64) -> BezPath {
    let mut path = BezPath::new();
    path.move_to((at, at));
    for _ in 0..1_000 {
        path.curve_to((at * 2.0, at), (at, at * 2.0), (at * 1.5, at * 1.5));
    }
    path
}

#[test]
fn a_path_past_the_largest_coordinate_has_no_curves_to_measure() {
    for at in [1.0e10, 1.0e130, 1.0e200, f64::INFINITY, f64::NAN] {
        assert_eq!(Curves::of(&[many_cubics(at)]), None, "{at}");
    }
    let mut broken = many_cubics(1.0);
    broken.curve_to((f64::NAN, 1.0), (2.0, f64::NAN), (3.0, 3.0));
    assert_eq!(Curves::of(&[broken]), None, "a number that is not one among numbers that are");
}

#[test]
fn a_large_path_within_the_largest_coordinate_is_measured_as_closely_as_its_numbers_are_known() {
    let far = Curves::of(&[many_cubics(1.0e8)]).unwrap();
    assert!(far.length().is_finite() && far.length() > 0.0);
    let (place, along, _) = far.nearest((1.0e8, 1.0e8)).unwrap();
    assert!((place.0 - 1.0e8).abs() < 1.0 && along >= 0.0, "{place:?}");
    assert!(far.at(far.length() / 3.0, None::<usize>).is_some());
}
