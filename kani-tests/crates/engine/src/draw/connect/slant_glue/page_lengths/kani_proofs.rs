//! Kani harnesses of the lengths of a page that decide which sides a line between two whole shapes joins ([`PageLengths`]).

use super::{Axis, PageLengths};
use crate::draw::connect::slant_glue::kani_proofs::{Eighths, any_box_in_eighths, in_units};

fn shorter_side(of: Eighths) -> i32 {
    (of.2 - of.0).min(of.3 - of.1)
}

/// The bend goes across first where the boxes are apart across the page by the pitch or more, less a tenth of the two shorter sides: told in whole eightieths of an inch, in which every one of these
/// lengths is a whole number and the tolerance lies between two of them. The numbers are the same for the two boxes in the other order, and so is the answer. For boxes on eighths of an inch within 2 in
/// of the origin, a pitch across in sixteenths up to 4 in, and one up and down that no two of them stand apart by.
#[kani::proof]
fn a_bend_goes_across_first_where_the_boxes_are_apart_across_by_the_pitch() {
    let (a, b) = (any_box_in_eighths(16), any_box_in_eighths(16));
    let pitch = i32::from(kani::any::<u8>() & 63);
    let page = PageLengths { per_inch: 1.0, leg: (0.125, 0.125), pitch: (f64::from(pitch) / 16.0, 100.0), spacing: None };
    let across = (b.0 - a.2).max(a.0 - b.2);
    let tenth = shorter_side(a) + shorter_side(b);
    let is_across = page.is_across_first(in_units(a), in_units(b));
    assert!(is_across == (10 * across >= 5 * pitch - tenth));
    // Boxes that share a stretch of x never do on a page with a pitch of more than that tenth.
    assert!(!(is_across && across < 0 && 5 * pitch > tenth));
    kani::cover!(is_across, "across first");
    kani::cover!(!is_across & (across > 0), "up or down first");
}

/// It does not where they are apart up and down by the other pitch or more, less that tenth. For the same boxes and pitches, on a page with a pitch across that any two boxes stand apart by.
#[kani::proof]
fn a_bend_goes_up_or_down_first_where_the_boxes_are_apart_up_and_down_by_the_pitch() {
    let (a, b) = (any_box_in_eighths(16), any_box_in_eighths(16));
    let pitch = i32::from(kani::any::<u8>() & 63);
    let page = PageLengths { per_inch: 1.0, leg: (0.125, 0.125), pitch: (-100.0, f64::from(pitch) / 16.0), spacing: None };
    let up = (b.1 - a.3).max(a.1 - b.3);
    let tenth = shorter_side(a) + shorter_side(b);
    let is_across = page.is_across_first(in_units(a), in_units(b));
    assert!(is_across == (10 * up < 5 * pitch - tenth));
    kani::cover!(is_across, "across first");
    kani::cover!(!is_across, "up or down first");
}

/// Boxes that are close together along a flow are close at every smaller gap too, for lengths of any size along either axis.
#[kani::proof]
fn boxes_are_close_up_to_one_gap() {
    let leg: (f64, f64) = (kani::any(), kani::any());
    kani::assume(leg.0 >= 0.0 && leg.0 <= 1.0e9 && leg.1 >= 0.0 && leg.1 <= 1.0e9);
    let page = PageLengths { per_inch: 1.0, leg, pitch: (1.0, 1.0), spacing: None };
    let axis = if kani::any() { Axis::X } else { Axis::Y };
    let (gap, larger): (f64, f64) = (kani::any(), kani::any());
    kani::assume(gap <= larger);
    if page.is_close(axis, larger) {
        assert!(page.is_close(axis, gap));
    }
    kani::cover!(page.is_close(axis, gap) & !page.is_close(axis, larger), "a gap that is close and a larger one that is not");
}

/// That one gap is twice the least leg along the axis: the least leg alone decides it. For gaps and legs in sixteenths, between two of which the tolerance lies, and for any numbers in the pitch, which has
/// no say in it.
#[kani::proof]
fn boxes_are_close_up_to_twice_the_least_leg_and_nothing_else_has_a_say() {
    let (across, up): (u8, u8) = (kani::any(), kani::any());
    let leg = (f64::from(across) / 16.0, f64::from(up) / 16.0);
    let page = PageLengths { per_inch: 1.0, leg, pitch: (kani::any(), kani::any()), spacing: None };
    let (axis, along) = if kani::any() { (Axis::X, across) } else { (Axis::Y, up) };
    let gap: i16 = kani::any();
    assert!(page.is_close(axis, f64::from(gap) / 16.0) == (i32::from(gap) <= 2 * i32::from(along)));
    kani::cover!(i32::from(gap) == 2 * i32::from(along), "boxes apart by just that gap");
    kani::cover!((gap > 32) & !page.is_close(axis, f64::from(gap) / 16.0), "boxes farther apart");
}
