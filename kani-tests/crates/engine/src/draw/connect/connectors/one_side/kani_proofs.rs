//! Kani harness of the line that goes round two boxes, out of the one and into the other by the same side ([`one_side`]).
//!
//! [`tidy`](super::tidy) makes a list as long as the points it keeps, which Kani does not hold. A stand-in gives the points as they are.

use super::*;

/// The line runs from its begin to its end by legs that are level or upright in turn: out by `$way`, along the side at the asked distance from the box, whatever the place of the begin is, and straight to the
/// end. For a box, a distance and two ends in sixteenths within 8 of the origin.
macro_rules! a_line_goes_round_by_one_side {
    ($name:ident, $way:expr) => {
        #[kani::proof]
        #[kani::unwind(6)]
        #[kani::stub(crate::draw::route::tidy, as_they_are)]
        fn $name() {
            let way: Dir = $way;
            let (left, bottom, right, top): (i8, i8, i8, i8) = kani::any();
            kani::assume(left < right && bottom < top);
            let ends: [(i8, i8); 2] = kani::any();
            let out: u8 = kani::any();
            let units = |v: i32| f64::from(v) / 16.0;
            let [left, bottom, right, top] = [left, bottom, right, top].map(i32::from);
            let quad: Quad = [(left, bottom), (right, bottom), (right, top), (left, top)].map(|(x, y)| (units(x), units(y)));
            let [b, e] = ends.map(|(x, y)| (units(i32::from(x)), units(i32::from(y))));
            let points = one_side([b, e], way, &quad, units(i32::from(out)));
            assert!(points.len() == 4 && points[0] == b && points[3] == e);
            let out = i32::from(out);
            let far = match way {
                Dir::Right => right + out,
                Dir::Left => left - out,
                Dir::Up => top + out,
                Dir::Down => bottom - out,
            };
            let along = |p: P| if way.horizontal() { p.0 } else { p.1 };
            let across = |p: P| if way.horizontal() { p.1 } else { p.0 };
            assert!(along(points[1]) == units(far) && along(points[2]) == units(far));
            assert!(across(points[1]) == across(b) && across(points[2]) == across(e));
            kani::cover!(along(b) == along(e), "two ends on one height");
        }
    };
}

a_line_goes_round_by_one_side!(a_line_goes_round_by_the_right_side, Dir::Right);
a_line_goes_round_by_one_side!(a_line_goes_round_by_the_left_side, Dir::Left);
a_line_goes_round_by_one_side!(a_line_goes_round_by_the_top, Dir::Up);
a_line_goes_round_by_one_side!(a_line_goes_round_by_the_bottom, Dir::Down);

/// The points as they are.
#[expect(dead_code, reason = "the stand-in for `tidy`: only `kani::stub` names it")]
fn as_they_are(points: Vec<P>) -> Vec<P> {
    points
}
