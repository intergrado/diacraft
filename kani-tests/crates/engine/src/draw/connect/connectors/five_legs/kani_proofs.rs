//! Kani harnesses of the line of five legs between two boxes that stand beside each other across its flow ([`five_legs`]).
//!
//! [`tidy`](super::tidy) makes a list as long as the points it keeps, which Kani does not hold. A stand-in gives the points as they are.

use super::*;

/// The line of five legs, for two boxes and two ends in sixteenths within 8 of the origin, on a blank page: there is one exactly where the boxes have room between them. It runs from its begin to its end by
/// legs that are level or upright in turn, the first and the last by `$way` and as long as each other. The leg between the boxes stands between them and on neither, and with `$is_half_way` in the middle.
macro_rules! five_legs_run_between_the_boxes {
    ($name:ident, $way:expr, $is_half_way:expr) => {
        #[kani::proof]
        #[kani::unwind(8)]
        #[kani::stub(crate::draw::route::tidy, as_they_are)]
        fn $name() {
            let (way, is_half_way): (Dir, bool) = ($way, $is_half_way);
            let (from, to) = (any_box(), any_box());
            let ends: [(i8, i8); 2] = kani::any();
            let [b, e] = ends.map(|(x, y)| (units(i32::from(x)), units(i32::from(y))));
            let lengths = Lengths::of_turns(1.0, (0.375, 0.375), (0.125, 0.125));
            let found = five_legs([b, e], way, [&in_units(from), &in_units(to)], is_half_way, &lengths);
            // The two boxes across the flow.
            let (a, z) = if way.horizontal() { ((from.1, from.3), (to.1, to.3)) } else { ((from.0, from.2), (to.0, to.2)) };
            let is_beyond = z.0 + z.1 > a.0 + a.1;
            let (low, high) = if is_beyond { (a.1, z.0) } else { (z.1, a.0) };
            assert!(found.is_some() == (low < high));
            let Some(points) = found else { return };
            assert!(points.len() == 6 && points[0] == b && points[5] == e);
            let place = |p: P| if way.horizontal() { p } else { (p.1, p.0) };
            let [begin, out, turn, back, before, end] = [0, 1, 2, 3, 4, 5].map(|at: usize| place(points[at]));
            assert!(out.1 == begin.1 && turn.0 == out.0 && back.1 == turn.1 && before.0 == back.0 && end.1 == before.1);
            assert!(turn.1 > units(low) && turn.1 < units(high));
            assert!(!is_half_way || turn.1 + turn.1 == units(low + high));
            let (first, last) =
                if matches!(way, Dir::Right | Dir::Up) { (out.0 - begin.0, end.0 - before.0) } else { (begin.0 - out.0, before.0 - end.0) };
            assert!(first > 0.0 && first <= 0.1875 && last == first);
            kani::cover!(is_beyond, "the second box beyond the first");
            kani::cover!(!is_beyond, "the first box beyond the second");
            kani::cover!(high - low == 1, "boxes a sixteenth of an inch apart");
        }
    };
}

five_legs_run_between_the_boxes!(five_legs_to_the_right_run_between_the_boxes, Dir::Right, false);
five_legs_run_between_the_boxes!(five_legs_to_the_left_run_half_way_between_the_boxes, Dir::Left, true);
five_legs_run_between_the_boxes!(five_legs_upward_run_half_way_between_the_boxes, Dir::Up, true);
five_legs_run_between_the_boxes!(five_legs_downward_run_between_the_boxes, Dir::Down, false);

/// Two boxes of any place and size up to a billion units from the origin, with more room between them than two edges are wide, on a page at one to one: the leg between them stands on neither's inner side, and
/// every place of the line is a number.
#[kani::proof]
#[kani::unwind(66)]
#[kani::stub(crate::draw::route::tidy, as_they_are)]
fn five_legs_between_any_two_boxes_hold_numbers_alone() {
    let (low, high): (f64, f64) = (kani::any(), kani::any());
    let ends: [P; 2] = kani::any();
    let is_near = |v: f64| v.abs() <= 1.0e9;
    kani::assume(is_near(low) && is_near(high) && is_near(ends[0].0) && is_near(ends[0].1) && is_near(ends[1].0) && is_near(ends[1].1));
    kani::assume(high - low >= 2.0e-6);
    let first: Quad = [(0.0, low - 1.0), (1.0, low - 1.0), (1.0, low), (0.0, low)];
    let second: Quad = [(0.0, high), (1.0, high), (1.0, high + 1.0), (0.0, high + 1.0)];
    let lengths = Lengths::of_turns(1.0, (0.375, 0.375), (0.125, 0.125));
    let Some(points) = five_legs(ends, Dir::Right, [&first, &second], kani::any(), &lengths) else { return };
    assert!(points.len() == 6 && points[0] == ends[0] && points[5] == ends[1]);
    assert!(points[2].1 >= low && points[2].1 <= high && points[3].1 == points[2].1);
    assert!(points[1].0.is_finite() && points[4].0.is_finite());
    kani::cover!(high - low < 1.0e-5, "boxes very near each other");
}

/// The left, bottom, right and top of a box in sixteenths, wider and taller than nothing.
fn any_box() -> (i32, i32, i32, i32) {
    let (left, bottom, right, top): (i8, i8, i8, i8) = kani::any();
    kani::assume(left < right && bottom < top);
    (i32::from(left), i32::from(bottom), i32::from(right), i32::from(top))
}

fn units(v: i32) -> f64 {
    f64::from(v) / 16.0
}

fn in_units((left, bottom, right, top): (i32, i32, i32, i32)) -> Quad {
    [(units(left), units(bottom)), (units(right), units(bottom)), (units(right), units(top)), (units(left), units(top))]
}

/// The points as they are.
#[expect(dead_code, reason = "the stand-in for `tidy`: only `kani::stub` names it")]
fn as_they_are(points: Vec<P>) -> Vec<P> {
    points
}
