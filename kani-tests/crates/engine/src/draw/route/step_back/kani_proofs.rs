//! Kani harnesses of the step of a line with one corner whose leg at the corner is too short ([`step_back`]), for ends and boxes in sixteenths of an inch on a page with 0.375 in between
//! shapes and 0.125 in from connector to shape.
//!
//! Each of the eight pairs of ways that meet at a corner has one harness, four for a last leg that is too short and four for a first one. The unit tests go over all eight for both.

use super::{Dir, Lengths, ON_EDGE, P, Quad, ahead, step_back};

/// A line that leaves by the way `$out` and comes to an end that is left by `$back`, whose last leg is shorter than the page's Connector to shape: where the box of the end lies ahead it goes over five
/// places from the one end to the other, each as it was given, and the last leg is half the space between shapes long. Else there is no step.
macro_rules! a_last_leg_that_is_too_short_steps_back {
    ($name:ident, $out:expr, $back:expr) => {
        #[kani::proof]
        #[kani::unwind(6)]
        fn $name() {
            let (out, back): (Dir, Dir) = ($out, $back);
            let of = any_box();
            let begin = (units(kani::any()), units(kani::any()));
            let end = any_place_on(of, back);
            let corner = if out.horizontal() { (end.0, begin.1) } else { (begin.0, end.1) };
            kani::assume(ahead(end, back, corner) < 0.125 - ON_EDGE);
            let found = step_back([begin, end], [out, back], [None, Some(&quad(of))], &lengths());
            let near_side = match out {
                Dir::Right => units(of.0) - begin.0,
                Dir::Left => begin.0 - units(of.2),
                Dir::Up => units(of.1) - begin.1,
                Dir::Down => begin.1 - units(of.3),
            };
            assert!(found.is_some() == (near_side > 0.0));
            let Some(points) = found else { return };
            assert_five_places(&points, begin, end);
            assert!(ahead(end, back, points[3]) == 0.1875);
            assert!(ahead(begin, out, points[1]) > 0.0 && ahead(begin, out, points[1]) < near_side);
            kani::cover!(near_side < 0.375, "a narrow gap");
        }
    };
}

a_last_leg_that_is_too_short_steps_back!(a_line_to_the_right_that_comes_to_the_bottom_of_a_shape_steps_back, Dir::Right, Dir::Down);
a_last_leg_that_is_too_short_steps_back!(a_line_to_the_left_that_comes_to_the_top_of_a_shape_steps_back, Dir::Left, Dir::Up);
a_last_leg_that_is_too_short_steps_back!(a_line_upward_that_comes_to_the_left_of_a_shape_steps_back, Dir::Up, Dir::Left);
a_last_leg_that_is_too_short_steps_back!(a_line_downward_that_comes_to_the_right_of_a_shape_steps_back, Dir::Down, Dir::Right);

/// The mirror image: a last leg that is long enough and a first one that is not. The first leg is half the space between shapes long then.
macro_rules! a_first_leg_that_is_too_short_steps_back {
    ($name:ident, $out:expr, $back:expr) => {
        #[kani::proof]
        #[kani::unwind(6)]
        fn $name() {
            let (out, back): (Dir, Dir) = ($out, $back);
            let of = any_box();
            let begin = any_place_on(of, out);
            let end = (units(kani::any()), units(kani::any()));
            let corner = if out.horizontal() { (end.0, begin.1) } else { (begin.0, end.1) };
            kani::assume(ahead(end, back, corner) >= 0.125 - ON_EDGE && ahead(begin, out, corner) < 0.125 - ON_EDGE);
            let found = step_back([begin, end], [out, back], [Some(&quad(of)), None], &lengths());
            let Some(points) = found else { return };
            assert_five_places(&points, begin, end);
            assert!(ahead(begin, out, points[1]) == 0.1875);
            kani::cover!(points.len() == 5, "a line that steps back");
        }
    };
}

a_first_leg_that_is_too_short_steps_back!(a_line_out_of_the_right_that_comes_from_above_steps_back, Dir::Right, Dir::Up);
a_first_leg_that_is_too_short_steps_back!(a_line_out_of_the_left_that_comes_from_below_steps_back, Dir::Left, Dir::Down);
a_first_leg_that_is_too_short_steps_back!(a_line_out_of_the_top_that_comes_from_the_right_steps_back, Dir::Up, Dir::Right);
a_first_leg_that_is_too_short_steps_back!(a_line_out_of_the_bottom_that_comes_from_the_left_steps_back, Dir::Down, Dir::Left);

/// A box in sixteenths: its left, bottom, right and top.
type Sides = (i8, i8, i8, i8);

fn units(v: i8) -> f64 {
    f64::from(v) / 16.0
}

fn quad(of: Sides) -> Quad {
    let (left, bottom, right, top) = (units(of.0), units(of.1), units(of.2), units(of.3));
    [(left, bottom), (right, bottom), (right, top), (left, top)]
}

fn any_box() -> Sides {
    let of: Sides = (kani::any(), kani::any(), kani::any(), kani::any());
    kani::assume(of.0 < of.2 && of.1 < of.3);
    of
}

/// A place on the side of the box that `way` leaves by.
fn any_place_on(of: Sides, way: Dir) -> P {
    let along: i8 = kani::any();
    let is_on = if way.horizontal() { along >= of.1 && along <= of.3 } else { along >= of.0 && along <= of.2 };
    kani::assume(is_on);
    match way {
        Dir::Right => (units(of.2), units(along)),
        Dir::Left => (units(of.0), units(along)),
        Dir::Up => (units(along), units(of.3)),
        Dir::Down => (units(along), units(of.1)),
    }
}

/// That `points` runs from `from` to `to` over five places by legs that are level and upright in turn, each of some length.
fn assert_five_places(points: &[P], from: P, to: P) {
    assert!(points.len() == 5);
    assert!(points[0] == from && points[4] == to);
    for i in 0..4 {
        let (is_level, is_upright) = (points[i].1 == points[i + 1].1, points[i].0 == points[i + 1].0);
        assert!(is_level != is_upright);
        assert!(i == 0 || is_level != (points[i - 1].1 == points[i].1));
    }
}

fn lengths() -> Lengths {
    Lengths::of_turns(1.0, (0.375, 0.375), (0.125, 0.125))
}

/// There is no step for two ways along one axis, and none where both legs at the corner are as long as the page's Connector to shape or longer.
#[kani::proof]
#[kani::unwind(6)]
fn long_enough_legs_and_ways_along_one_axis_take_no_step() {
    let any_way = || match kani::any::<u8>() % 4 {
        0 => Dir::Right,
        1 => Dir::Up,
        2 => Dir::Left,
        _ => Dir::Down,
    };
    let (out, back) = (any_way(), any_way());
    let (begin, end) = ((units(kani::any()), units(kani::any())), (units(kani::any()), units(kani::any())));
    let corner = if out.horizontal() { (end.0, begin.1) } else { (begin.0, end.1) };
    let is_one_axis = out.horizontal() == back.horizontal();
    kani::assume(is_one_axis || (ahead(begin, out, corner) >= 0.125 && ahead(end, back, corner) >= 0.125));
    let of = quad((-16, -16, 16, 16));
    assert!(step_back([begin, end], [out, back], [Some(&of), Some(&of)], &lengths()).is_none());
    kani::cover!(is_one_axis, "two ways along one axis");
    kani::cover!(!is_one_axis, "two legs that are long enough");
}
