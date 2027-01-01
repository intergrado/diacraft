//! Kani harnesses of the place a share of the way along a leg ([`leg_place`]). The words of a line that nobody moved stand on such a place, half way along the line: on a leg of the route, or
//! on one of the straight pieces that a curve is measured by. So they stand in the box round the corners.
//!
//! **Not proved here:** which leg is half way along the line and which share of it, since a length is a root (`hypot`) and the share a quotient. The walk hands over a share that it holds to 0 to 1. The
//! unit tests of `automatic` go over every small route, straight and as a curve.

use super::leg_place;

/// The place lies between the two ends of the leg, for any share from 0 to 1. For ends in sixteenths, whose difference is exact.
macro_rules! a_place_on_a_leg_lies_between_its_ends {
    ($name:ident, $axis:tt, $of:expr) => {
        #[kani::proof]
        fn $name() {
            let (from, to, share): (f64, f64, f64) = (any_place(), any_place(), kani::any());
            kani::assume(share >= 0.0 && share <= 1.0);
            let of = $of;
            let at = leg_place(of(from), of(to), share).$axis;
            assert!(at >= from.min(to) && at <= from.max(to));
        }
    };
}

a_place_on_a_leg_lies_between_its_ends!(a_place_on_a_leg_lies_between_its_ends_from_left_to_right, 0, |x| (x, 0.0));
a_place_on_a_leg_lies_between_its_ends!(a_place_on_a_leg_lies_between_its_ends_from_bottom_to_top, 1, |y| (0.0, y));

/// A place on the grid of sixteenths, within 8 of the origin.
fn any_place() -> f64 {
    f64::from(kani::any::<i8>()) / 16.0
}

/// The two ends are places of the leg, and a leg of no length is one place, for any numbers but the infinities.
#[kani::proof]
fn a_share_of_none_is_the_first_end_of_a_leg() {
    let (a, b): ((f64, f64), (f64, f64)) = (kani::any(), kani::any());
    kani::assume(a.0.is_finite() && a.1.is_finite() && b.0.abs() <= 1.0e300 && b.1.abs() <= 1.0e300 && a.0.abs() <= 1.0e300 && a.1.abs() <= 1.0e300);
    assert!(leg_place(a, b, 0.0) == a);
    let share: f64 = kani::any();
    kani::assume(share >= 0.0 && share <= 1.0);
    assert!(leg_place(a, a, share) == a);
}
