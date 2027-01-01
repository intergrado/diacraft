//! Kani harnesses of where the two shapes of a line stand, seen across the way it runs ([`Stand::of`]): the room between the boxes, and the shortest side of the two.
//!
//! The boxes are taken by their sides. That four corners give the box round them, in any order, is what the least and the most of four numbers are.

use super::Stand;
use crate::draw::route::Axis;
use crate::draw::route_clear::Quad;

/// Below 0 exactly where the two boxes share a stretch across the run, and 0 exactly where one ends at the place at which the other begins. For boxes of any size at any two places.
macro_rules! the_room_is_below_nothing_where_the_boxes_share_a_stretch {
    ($name:ident, $run:expr, $low:tt, $high:tt) => {
        #[kani::proof]
        #[kani::unwind(6)]
        fn $name() {
            let (a, b) = (any_box(), any_box());
            let room = Stand::of(&quad(a), &quad(b), $run).room;
            let share = a.$low < b.$high && b.$low < a.$high;
            let touch = !share && (a.$low == b.$high || b.$low == a.$high);
            assert!((room < 0.0) == share);
            assert!((room == 0.0) == touch);
            kani::cover!(share, "boxes that share a stretch");
            kani::cover!(touch, "boxes that touch");
            kani::cover!(room > 0.0, "boxes that stand apart");
        }
    };
}

the_room_is_below_nothing_where_the_boxes_share_a_stretch!(
    across_a_level_line_the_room_is_below_nothing_where_the_boxes_share_a_stretch,
    Axis::X,
    1,
    3
);

the_room_is_below_nothing_where_the_boxes_share_a_stretch!(
    across_an_upright_line_the_room_is_below_nothing_where_the_boxes_share_a_stretch,
    Axis::Y,
    0,
    2
);

/// The room is the larger of the two ways from the end of one box to the begin of the other, for boxes in sixteenths. That number is the same with the two boxes changed over, and so is the room.
macro_rules! the_room_is_the_same_with_the_boxes_changed_over {
    ($name:ident, $run:expr, $low:tt, $high:tt) => {
        #[kani::proof]
        #[kani::unwind(6)]
        fn $name() {
            let (a, b) = (any_box_in_sixteenths(), any_box_in_sixteenths());
            let room = f64::from((b.$low - a.$high).max(a.$low - b.$high)) / 16.0;
            assert!(Stand::of(&in_units(a), &in_units(b), $run).room == room);
            kani::cover!(room < 0.0, "boxes that share a stretch");
            kani::cover!(room > 0.0, "boxes that stand apart");
        }
    };
}

the_room_is_the_same_with_the_boxes_changed_over!(across_a_level_line_the_room_is_the_same_with_the_boxes_changed_over, Axis::X, 1, 3);
the_room_is_the_same_with_the_boxes_changed_over!(across_an_upright_line_the_room_is_the_same_with_the_boxes_changed_over, Axis::Y, 0, 2);

/// The left, bottom, right and top of a box.
type Sides<T> = (T, T, T, T);

fn quad((left, bottom, right, top): Sides<f64>) -> Quad {
    [(left, bottom), (right, bottom), (right, top), (left, top)]
}

/// A box of any size and place, a place of no size too.
fn any_box() -> Sides<f64> {
    let sides: Sides<f64> = kani::any();
    kani::assume(sides.0.is_finite() && sides.1.is_finite() && sides.2.is_finite() && sides.3.is_finite());
    kani::assume(sides.0 <= sides.2 && sides.1 <= sides.3);
    sides
}

/// A box in sixteenths, within 8 of the origin.
fn any_box_in_sixteenths() -> Sides<i32> {
    let (left, bottom, right, top): Sides<i8> = kani::any();
    kani::assume(left <= right && bottom <= top);
    (i32::from(left), i32::from(bottom), i32::from(right), i32::from(top))
}

fn in_units((left, bottom, right, top): Sides<i32>) -> Quad {
    let units = |v: i32| f64::from(v) / 16.0;
    quad((units(left), units(bottom), units(right), units(top)))
}

/// The side is the shortest of the four that has a length, and 0 where none has, for a line of either run. The shortest of four is the same with the two boxes changed over. For boxes in sixteenths.
#[kani::proof]
#[kani::unwind(6)]
fn the_side_is_the_shortest_that_has_a_length() {
    let (a, b) = (any_box_in_sixteenths(), any_box_in_sixteenths());
    let run = if kani::any() { Axis::X } else { Axis::Y };
    let shorter = |least: i32, side: i32| if side > 0 && (least == 0 || side < least) { side } else { least };
    let least = shorter(shorter(shorter(shorter(0, a.2 - a.0), a.3 - a.1), b.2 - b.0), b.3 - b.1);
    assert!(Stand::of(&in_units(a), &in_units(b), run).side == f64::from(least) / 16.0);
    kani::cover!(least == 0, "two places of no size");
    kani::cover!((a.2 == a.0) & (a.3 == a.1) & (least > 0), "a free place and a box");
}

/// A side no longer than an edge is wide is none: beside one of any such length, a box one unit wide and tall gives its own side, and a side just longer than an edge counts.
#[kani::proof]
#[kani::unwind(6)]
fn a_side_no_longer_than_an_edge_is_wide_is_none() {
    let width: f64 = kani::any();
    kani::assume(width >= 0.0 && width <= 1.0);
    let side = Stand::of(&quad((0.0, 0.0, 1.0, 1.0)), &quad((0.0, 5.0, width, 6.0)), Axis::Y).side;
    assert!(side == if width > 1.0e-6 { width } else { 1.0 });
    kani::cover!((width > 0.0) & (side == 1.0), "a side too short to count");
}
