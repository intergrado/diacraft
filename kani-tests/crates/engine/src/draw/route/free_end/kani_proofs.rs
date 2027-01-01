//! Kani harnesses of the line between two free places ([`between_free`]), for places in sixteenths within 8 of the origin on a blank page: both the line and the one tried in its place.
//! And of the line from a point of a shape to a place in the shape: its glued centre ([`into_centre`]) and any free place ([`into_shape`]), for boxes of any size in sixteenths.
//!
//! [`tidy`](crate::draw::route::tidy) has a stand-in, as in the harnesses of `facing`: the unit tests go over the same grid with the real one.
//!
//! **Not proved here:** the other ways of [`behind`](super::behind), which draws round the shape of the held end. The unit tests go over a grid of places round a box.

use super::*;
use crate::draw::style::Flow;

/// A line between two free places, apart one way or both, in the style: it and the one tried in its place run from the begin to the end over at most four points, each leg level or upright and of some
/// length.
macro_rules! a_line_between_free_places_joins_them {
    ($name:ident, $style:expr, $upright:expr) => {
        #[kani::proof]
        #[kani::unwind(6)]
        #[kani::stub(crate::draw::route::tidy, as_they_are)]
        fn $name() {
            let places: (i8, i8, i8, i8) = (kani::any(), kani::any(), kani::any(), kani::any());
            kani::assume(places.0 != places.2 || places.1 != places.3);
            let units = |v: i8| f64::from(v) / 16.0;
            let (b, e) = ((units(places.0), units(places.1)), (units(places.2), units(places.3)));
            let turning = Turning { style: $style, is_curved: false, upright: $upright, avenue: 0.375, per_inch: 1.0 };
            let lengths = Lengths::of_turns(1.0, (0.375, 0.375), (0.125, 0.125));
            let (first, other) = between_free(b, e, &turning, &lengths);
            assert!(is_a_line(&first, b, e));
            if let Some(other) = &other {
                assert!(is_a_line(other, b, e));
            }
            kani::cover!(first.len() == 2, "two places in line");
            kani::cover!(first.len() > 2, "two places apart both ways");
        }
    };
}

a_line_between_free_places_joins_them!(a_right_angle_line_between_free_places_joins_them, RouteStyle::RightAngle, Axis::Y);
a_line_between_free_places_joins_them!(a_level_flowchart_line_between_free_places_joins_them, RouteStyle::Flowchart(Flow::LeftToRight), Axis::Y);
a_line_between_free_places_joins_them!(an_upright_flowchart_line_between_free_places_joins_them, RouteStyle::Flowchart(Flow::TopToBottom), Axis::X);

a_line_between_free_places_joins_them!(
    a_line_of_an_organization_chart_between_free_places_joins_them,
    RouteStyle::OrgChart(Flow::TopToBottom),
    Axis::Y
);

a_line_between_free_places_joins_them!(a_tree_line_between_free_places_joins_them, RouteStyle::Tree(Flow::TopToBottom), Axis::Y);
a_line_between_free_places_joins_them!(a_simple_line_between_free_places_joins_them, RouteStyle::Simple(Flow::LeftToRight), Axis::Y);
a_line_between_free_places_joins_them!(a_simple_line_that_leaves_level_between_free_places_joins_them, RouteStyle::SimpleLevelFirst, Axis::Y);

/// The line from the middle of a side of a box to its centre: from the one to the other by legs that are level and upright in turn and of some length, so that none runs back over another, the last from
/// straight below. It leaves by its way, and every leg between the first and the last stands a turn outside the box, but for the point at the bottom, whose line is one leg.
macro_rules! the_centre_is_reached_from_below {
    ($name:ident, $way:expr, $corners:expr) => {
        #[kani::proof]
        #[kani::unwind(8)]
        fn $name() {
            let (half_width, half_height): (u8, u8) = (kani::any(), kani::any());
            kani::assume(half_width > 0 && half_height > 0);
            let (x, y) = (f64::from(half_width) / 16.0, f64::from(half_height) / 16.0);
            let (t, centre) = (0.1875, (0.0, 0.0));
            let way: Dir = $way;
            let (from, out) = match way {
                Dir::Right => ((x, 0.0), (x + t, 0.0)),
                Dir::Left => ((-x, 0.0), (-x - t, 0.0)),
                Dir::Up => ((0.0, y), (0.0, y + t)),
                Dir::Down => ((0.0, -y), (0.0, -y - t)),
            };
            let points = into_centre(from, way.vector(), centre, out, ((-x - t, x + t), (-y - t, y + t)));
            let count: usize = $corners;
            assert!(points.len() == count);
            assert!(points[0] == from && points[count - 1] == centre);
            let is_level = |i: usize| points[i].1 == points[i + 1].1;
            let is_upright = |i: usize| points[i].0 == points[i + 1].0;
            for i in 0..count - 1 {
                assert!(is_level(i) != is_upright(i));
                assert!(i == 0 || is_level(i) != is_level(i - 1));
                if i > 0 && i < count - 2 {
                    let (a, b) = (points[i], points[i + 1]);
                    assert!(a.0.max(b.0) <= -x - t || a.0.min(b.0) >= x + t || a.1.max(b.1) <= -y - t || a.1.min(b.1) >= y + t);
                }
            }
            assert!(points[count - 2].0 == 0.0 && points[count - 2].1 < 0.0);
            assert!(count == 2 || points[1] == out);
        }
    };
}

the_centre_is_reached_from_below!(the_centre_is_reached_from_below_by_a_line_from_the_left, Dir::Left, 5);
the_centre_is_reached_from_below!(the_centre_is_reached_from_below_by_a_line_from_the_right, Dir::Right, 5);
the_centre_is_reached_from_below!(the_centre_is_reached_from_below_by_a_line_from_the_top, Dir::Up, 6);
the_centre_is_reached_from_below!(the_centre_is_reached_from_below_by_a_line_from_the_bottom, Dir::Down, 2);

/// The line from the middle of a side of a box to a free place in the box: one leg straight in where the two are in line, and else four points by legs that are level and upright in turn and of some
/// length, so that none runs back over another. The first leaves by the way of the side, the second runs along the side an eighth of an inch outside it, and the last comes in from there.
macro_rules! a_place_in_the_shape_is_reached_by_the_side_that_the_line_left {
    ($name:ident, $way:expr) => {
        #[kani::proof]
        #[kani::unwind(6)]
        fn $name() {
            let (half_width, half_height, right, up): (u8, u8, i8, i8) = (kani::any(), kani::any(), kani::any(), kani::any());
            kani::assume(i32::from(right).abs() < i32::from(half_width) && i32::from(up).abs() < i32::from(half_height));
            let units = |v: i32| f64::from(v) / 16.0;
            let (x, y) = (units(i32::from(half_width)), units(i32::from(half_height)));
            let (near, to) = (0.125, (units(i32::from(right)), units(i32::from(up))));
            let way: Dir = $way;
            let v = way.vector();
            let from = match way {
                Dir::Right => (x, 0.0),
                Dir::Left => (-x, 0.0),
                Dir::Up => (0.0, y),
                Dir::Down => (0.0, -y),
            };
            let out = step(from, way, near);
            let points = into_shape(from, v, to, out, ((-x - near, x + near), (-y - near, y + near)));
            let is_in_line = if way.horizontal() { up == 0 } else { right == 0 };
            if is_in_line {
                assert!(points.len() == 2 && points[0] == from && points[1] == to);
            } else {
                assert!(points.len() == 4);
                assert!(points[0] == from && points[1] == out && points[3] == to);
                let corner = if way.horizontal() { (out.0, to.1) } else { (to.0, out.1) };
                assert!(points[2] == corner && corner != out && corner != to);
            }
            kani::cover!(is_in_line, "a place in line with the point");
            kani::cover!(!is_in_line, "a place beside it");
        }
    };
}

a_place_in_the_shape_is_reached_by_the_side_that_the_line_left!(a_place_in_the_shape_is_reached_from_the_left_by_a_line_from_the_left, Dir::Left);
a_place_in_the_shape_is_reached_by_the_side_that_the_line_left!(a_place_in_the_shape_is_reached_from_the_right_by_a_line_from_the_right, Dir::Right);
a_place_in_the_shape_is_reached_by_the_side_that_the_line_left!(a_place_in_the_shape_is_reached_from_above_by_a_line_from_the_top, Dir::Up);
a_place_in_the_shape_is_reached_by_the_side_that_the_line_left!(a_place_in_the_shape_is_reached_from_below_by_a_line_from_the_bottom, Dir::Down);

/// The points as they are.
#[expect(dead_code, reason = "the stand-in for `tidy`: only `kani::stub` names it")]
fn as_they_are(points: Vec<P>) -> Vec<P> {
    points
}

/// Whether `points` runs from `b` to `e` over two to four points, each leg level or upright, and none of no length where the two places are apart both ways.
fn is_a_line(points: &[P], b: P, e: P) -> bool {
    let is_leg = |p: P, q: P| (p.0 == q.0) != (p.1 == q.1);
    match points {
        [p, q] => *p == b && *q == e && is_leg(b, e),
        [p, q, r] => *p == b && *r == e && is_leg(b, *q) && is_leg(*q, e),
        [p, q, r, s] => *p == b && *s == e && is_leg(b, *q) && is_leg(*q, *r) && is_leg(*r, e),
        _ => false,
    }
}
