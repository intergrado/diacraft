use kurbo::{CubicBez, Point};

use super::super::arm::length_to;
use super::*;

fn line(x: f64, y: f64) -> (CubicBez, f64) {
    let to = Point::new(x, y);
    (CubicBez::new(Point::ZERO, Point::ZERO.lerp(to, 1.0 / 3.0), Point::ZERO.lerp(to, 2.0 / 3.0), to), to.to_vec2().hypot())
}

/// A right angle: down the y axis to the corner, then along the x axis; both sides are 2 long.
fn right_angle() -> Bend {
    let most = share(2.0, 2.0);
    Bend {
        before: Arm::new([line(0.0, 2.0)].into_iter(), false, most),
        after: Arm::new([line(2.0, 0.0)].into_iter(), true, most),
        turn: std::f64::consts::FRAC_PI_2,
        most,
    }
}

#[test]
fn a_corner_may_take_half_of_the_shorter_side() {
    assert!((share(3.0, 1.0) - 0.5).abs() < f64::EPSILON && (share(1.0, 3.0) - 0.5).abs() < f64::EPSILON);
}

#[test]
fn a_right_angle_is_touched_at_the_radius_and_at_half_a_side_at_most() {
    let mut searches = Searches(0);
    let touch = right_angle().touch(0.5, &mut searches).expect("a circle");
    assert!((touch.center - Vec2::new(0.5, 0.5)).hypot() < 1.0e-9 && (touch.turn - std::f64::consts::FRAC_PI_2).abs() < 1.0e-9, "{touch:?}");
    assert!((touch.before.along - 0.25).abs() < 1.0e-9 && (touch.after.along - 0.25).abs() < 1.0e-9);
    // A circle of 1.5 inches would touch both sides too, past their middle.
    for radius in [1.5, 100.0] {
        let widest = right_angle().touch(radius, &mut searches).expect("a circle");
        assert!((widest.radius - 1.0).abs() < 1.0e-9, "{widest:?}");
    }
}

#[test]
fn a_curve_that_bends_tighter_than_the_radius_is_searched_by_halves_and_a_path_has_so_many_searches() {
    // A wall to the left of the corner, and a floor that turns back over it at a height of 0.2 before it goes up beside the wall: no circle past a radius of 0.1 fits between floor and roof.
    let line = |from: Point, to: Point| (CubicBez::new(from, from.lerp(to, 1.0 / 3.0), from.lerp(to, 2.0 / 3.0), to), from.distance(to));
    let round = CubicBez::new((0.5, 0.0), (0.633, 0.0), (0.633, 0.2), (0.5, 0.2));
    let floor = [
        line(Point::ZERO, Point::new(0.5, 0.0)),
        (round, length_to(&round, 1.0)),
        line(Point::new(0.5, 0.2), Point::new(0.05, 0.2)),
        line(Point::new(0.05, 0.2), Point::new(0.05, 5.0)),
    ];
    let most = share(6.0, floor.iter().map(|(_, length)| length).sum());
    let bend = Bend {
        before: Arm::new([line(Point::ZERO, Point::new(0.0, 6.0))].into_iter(), false, most),
        after: Arm::new(floor.into_iter(), true, most),
        turn: std::f64::consts::FRAC_PI_2,
        most,
    };
    let mut searches = Searches(1);
    let found = bend.touch(0.4, &mut searches).expect("the largest circle that fits");
    assert!(found.radius > 0.09 && found.radius < 0.13, "{found:?}");
    assert_eq!(searches.0, 0);
    assert!(bend.touch(0.4, &mut searches).is_none(), "no search is left");
    assert!(bend.touch(0.05, &mut searches).is_some(), "a circle that fits needs none");
}
