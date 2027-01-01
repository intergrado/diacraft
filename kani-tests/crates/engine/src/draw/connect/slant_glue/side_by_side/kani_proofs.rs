//! Kani harnesses of two boxes that share a stretch of one axis and are apart on the other ([`SideBySide`]), for boxes with their corners on eighths of an inch, 4 in from the origin at the most.
//!
//! What each says is worked out beside it in whole eighths. A rule told by numbers that do not change with the order of the two boxes, or with the axis they share, so holds for both orders and both
//! axes.

use super::{Box2, SideBySide};
use crate::draw::connect::slant_glue::kani_proofs::{Eighths, any_box_in_eighths, in_units};
use crate::draw::connect::slant_glue::{Joint, PageLengths};
use crate::draw::route::Dir;

/// Two boxes in eighths, and what stands on the axis they share and on the one they are apart on: their stretches on the first, and the way from the first to the second along the other. `None` for boxes
/// that share no stretch, or one of each axis.
struct Beside {
    of_a: (i32, i32),
    of_b: (i32, i32),
    toward: Dir,
}

impl Beside {
    fn of(a: Eighths, b: Eighths) -> Option<Beside> {
        let (level, tall) = (((a.0, a.2), (b.0, b.2)), ((a.1, a.3), (b.1, b.3)));
        let shares = |(a, b): ((i32, i32), (i32, i32))| a.0 < b.1 && b.0 < a.1;
        let is_apart = |(a, b): ((i32, i32), (i32, i32))| a.1 < b.0 || b.1 < a.0;
        if shares(level) && is_apart(tall) {
            Some(Beside { of_a: level.0, of_b: level.1, toward: if tall.1.0 > tall.0.1 { Dir::Up } else { Dir::Down } })
        } else if shares(tall) && is_apart(level) {
            Some(Beside { of_a: tall.0, of_b: tall.1, toward: if level.1.0 > level.0.1 { Dir::Right } else { Dir::Left } })
        } else {
            None
        }
    }

    /// Twice the way from the middle of the first stretch to the middle of the second.
    fn twice_aslant(&self) -> i32 {
        self.of_b.0 + self.of_b.1 - self.of_a.0 - self.of_a.1
    }

    /// The way along the shared axis, up or to the right for middles that line up.
    fn aslant(&self) -> Dir {
        match (self.toward.horizontal(), self.twice_aslant() >= 0) {
            (true, true) => Dir::Up,
            (true, false) => Dir::Down,
            (false, true) => Dir::Right,
            (false, false) => Dir::Left,
        }
    }
}

/// A page of any pitch from nothing to 100 in.
fn any_page() -> PageLengths {
    let pitch: (f64, f64) = (kani::any(), kani::any());
    kani::assume(pitch.0 >= 0.0 && pitch.0 <= 100.0 && pitch.1 >= 0.0 && pitch.1 <= 100.0);
    PageLengths { per_inch: 1.0, leg: (0.125, 0.125), pitch, spacing: None }
}

/// The stand-in for [`SideBySide::is_short`] where two boxes share enough.
#[expect(dead_code, reason = "the stand-in for `is_short`: only `kani::stub` names it")]
fn never_short(_: &SideBySide) -> bool {
    false
}

fn shorter_side(of: Eighths) -> i32 {
    (of.2 - of.0).min(of.3 - of.1)
}

/// Two boxes are side by side exactly where they share a stretch of one axis and are apart on the other. The second lies where its box says, and the two ways run along different axes: turned about for the
/// boxes in the other order, but for `aslant` where the middles line up. For boxes within 2 in of the origin.
#[kani::proof]
fn boxes_that_share_a_stretch_of_one_axis_alone_are_side_by_side() {
    let (a, b) = (any_box_in_eighths(16), any_box_in_eighths(16));
    let found = SideBySide::of(in_units(a), in_units(b));
    let want = Beside::of(a, b);
    assert!(found.is_some() == want.is_some());
    if let (Some(found), Some(want)) = (found, want) {
        assert!(found.toward == want.toward && found.aslant == want.aslant());
        assert!(found.toward.horizontal() != found.aslant.horizontal());
        assert!(found.is_in_line() == (want.twice_aslant() == 0));
    }
    kani::cover!(found.is_some(), "two boxes side by side");
    kani::cover!(found.is_none(), "two that are not");
}

/// Two boxes touch exactly where they share a stretch of one axis and the one ends on the other axis where the other begins: at a corner alone they do not. The second lies where its box says, and a middle that is level
/// with the first one's counts as one to the right or above. There is no room between them. For boxes within 2 in of the origin.
#[kani::proof]
fn boxes_that_end_where_the_other_begins_along_a_stretch_touch() {
    let (a, b) = (any_box_in_eighths(16), any_box_in_eighths(16));
    let shares = |a: (i32, i32), b: (i32, i32)| a.0 < b.1 && b.0 < a.1;
    let meets = |a: (i32, i32), b: (i32, i32)| a.1 == b.0 || b.1 == a.0;
    let (level, tall) = (((a.0, a.2), (b.0, b.2)), ((a.1, a.3), (b.1, b.3)));
    let is_over = shares(level.0, level.1) && meets(tall.0, tall.1);
    let is_beside = shares(tall.0, tall.1) && meets(level.0, level.1);
    let found = SideBySide::touching(in_units(a), in_units(b));
    assert!(found.is_some() == (is_over || is_beside));
    let Some(found) = found else { return };
    let across = if b.0 + b.2 >= a.0 + a.2 { Dir::Right } else { Dir::Left };
    let up = if b.1 + b.3 >= a.1 + a.3 { Dir::Up } else { Dir::Down };
    assert!((found.toward, found.aslant) == if is_over { (up, across) } else { (across, up) });
    assert!(found.gap() == 0.0);
    assert!(SideBySide::of(in_units(a), in_units(b)).is_none());
    kani::cover!(is_over & (a.1 == b.3), "the second box under the first");
    kani::cover!(is_beside & (a.2 == b.0), "the second box to the right of the first");
}

/// The two ways of the same pair in the other order are the opposite ones, but for `aslant` where the middles line up. For boxes within 2 in of the origin.
#[kani::proof]
fn in_the_other_order_the_two_ways_are_the_opposite_ones() {
    let (a, b) = (any_box_in_eighths(16), any_box_in_eighths(16));
    let (one, other) = (SideBySide::of(in_units(a), in_units(b)), SideBySide::of(in_units(b), in_units(a)));
    assert!(one.is_some() == other.is_some());
    if let (Some(one), Some(other)) = (one, other) {
        assert!(one.toward == other.toward.opposite());
        assert!((one.aslant == other.aslant.opposite()) != one.is_in_line());
    }
    kani::cover!(one.is_some_and(|one| one.is_in_line()), "two middles that line up");
}

/// The two bends go round two different corners: each leaves by a side and enters by one across it, and the begin of the one is the opposite of the end of the other. For any page.
#[kani::proof]
fn the_two_bends_go_round_two_corners() {
    let (a, b) = (any_box_in_eighths(32), any_box_in_eighths(32));
    let Some(beside) = SideBySide::of(in_units(a), in_units(b)) else { return };
    let [first, other] = beside.bends(&any_page());
    for sides in [first, other] {
        assert!(sides.joint == Joint::Bend && sides.begin.horizontal() != sides.end.horizontal());
    }
    assert!(first.begin == other.end.opposite() && other.begin == first.end.opposite());
    assert!(first.begin.horizontal() != other.begin.horizontal());
    kani::cover!(first.begin == beside.toward, "the bend out of the side that faces the second box comes first");
    kani::cover!(first.begin == beside.aslant, "the other one comes first");
}

/// Of boxes that share a tenth of their shorter sides or more, the first bend leaves by the left or the right side, but where the second box lies to the left and above. A box to the left whose middle is
/// level with the first one's counts as one above. The stretch is taken for long enough: when it is so is a proof of its own.
#[kani::proof]
#[kani::stub(SideBySide::is_short, never_short)]
fn between_boxes_that_share_enough_the_first_bend_goes_across_but_up_and_to_the_left() {
    let (a, b) = (any_box_in_eighths(32), any_box_in_eighths(32));
    let Some(beside) = SideBySide::of(in_units(a), in_units(b)) else { return };
    let is_left = b.0 + b.2 < a.0 + a.2;
    let is_above = b.1 + b.3 >= a.1 + a.3;
    let [first, _] = beside.bends(&any_page());
    assert!(first.begin.horizontal() != (is_left && is_above));
    kani::cover!(is_left & is_above, "a box to the left and above");
    kani::cover!(!is_left & is_above, "a box to the right and above");
}

/// The stretch is short where it is less than a tenth of the two shorter sides together: whole numbers that the order of the boxes and the axis they share do not change, and of which only the stretch
/// grows for the same two boxes that share more. For boxes within 2 in of the origin.
#[kani::proof]
fn a_stretch_is_short_under_a_tenth_of_the_two_shorter_sides() {
    let (a, b) = (any_box_in_eighths(16), any_box_in_eighths(16));
    let (Some(beside), Some(want)) = (SideBySide::of(in_units(a), in_units(b)), Beside::of(a, b)) else { return };
    let stretch = want.of_a.1.min(want.of_b.1) - want.of_a.0.max(want.of_b.0);
    assert!(beside.is_short() == (10 * stretch < shorter_side(a) + shorter_side(b)));
    kani::cover!(beside.is_short(), "a short stretch");
    kani::cover!(10 * stretch == shorter_side(a) + shorter_side(b), "a stretch of just a tenth");
}

/// The place in the middle of what the second box does not cover stands on the side of the first box that faces the second, strictly between the ends of that side and outside the stretch of the second.
/// There is none exactly where one of the two stretches holds the other, a shared edge included.
#[kani::proof]
fn what_the_second_box_does_not_cover_is_on_the_side_of_the_first_and_outside_the_second() {
    let (a, b) = (any_box_in_eighths(32), any_box_in_eighths(32));
    let (Some(beside), Some(want)) = (SideBySide::of(in_units(a), in_units(b)), Beside::of(a, b)) else { return };
    let holds = |of: (i32, i32), other: (i32, i32)| of.0 <= other.0 && of.1 >= other.1;
    let place = beside.uncovered();
    assert!(place.is_none() == (holds(want.of_a, want.of_b) || holds(want.of_b, want.of_a)));
    let Some(place) = place else { return };
    let units = |v: i32| f64::from(v) / 8.0;
    let (on_the_side, along, side) = match want.toward {
        Dir::Right => (place.0, place.1, a.2),
        Dir::Left => (place.0, place.1, a.0),
        Dir::Up => (place.1, place.0, a.3),
        Dir::Down => (place.1, place.0, a.1),
    };
    assert!(on_the_side == units(side));
    assert!(along > units(want.of_a.0) && along < units(want.of_a.1));
    assert!(along < units(want.of_b.0) || along > units(want.of_b.1));
    kani::cover!(along < units(want.of_b.0), "a place under the second box or to its left");
    kani::cover!(along > units(want.of_b.1), "a place over it or to its right");
}

/// Nothing panics and no answer is made up, for boxes of any numbers: none for corners that are no finite numbers, and for the others, up to 1e150 and of any order, the asks have an end.
#[kani::proof]
fn boxes_of_any_numbers_do_no_harm() {
    let (a, b): (Box2, Box2) = (kani::any(), kani::any());
    let numbers = [a.0.0, a.0.1, a.1.0, a.1.1, b.0.0, b.0.1, b.1.0, b.1.1];
    let is_finite = |v: f64| v.is_finite();
    let all = is_finite(numbers[0]) & is_finite(numbers[1]) & is_finite(numbers[2]) & is_finite(numbers[3]);
    let all = all & is_finite(numbers[4]) & is_finite(numbers[5]) & is_finite(numbers[6]) & is_finite(numbers[7]);
    if !all {
        assert!(SideBySide::of(a, b).is_none());
        return;
    }
    let is_near = |v: f64| v.abs() <= 1.0e150;
    kani::assume(is_near(numbers[0]) && is_near(numbers[1]) && is_near(numbers[2]) && is_near(numbers[3]));
    kani::assume(is_near(numbers[4]) && is_near(numbers[5]) && is_near(numbers[6]) && is_near(numbers[7]));
    let Some(beside) = SideBySide::of(a, b) else { return };
    let [first, other] = beside.bends(&any_page());
    assert!(first.begin != other.begin);
    let _ = (beside.is_in_line(), beside.uncovered(), beside.along(beside.middles(first)));
}
