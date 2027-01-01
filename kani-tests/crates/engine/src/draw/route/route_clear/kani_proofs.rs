//! Kani harnesses of whether a level or an upright leg goes into a box, or runs along it too near ([`enters_beyond`], [`runs_near`]).
//!
//! The box is a plain one, 1 by 0.75 in about the origin, and the leg goes from half an inch or more beyond it on the one side to as far beyond it on the other, so that no product and no quotient has two numbers that are
//! not told. `f64::hypot` is a function of the C library, which Kani does not model: [`along_an_axis`] stands in, and is exact for a side that is level or upright.
//!
//! **Not proved here:** a leg that ends before the box or in it, for which two lengths that are not told are divided, a box that is turned, and the ways round, which are chosen among lists. The unit tests go
//! over all three.

use super::{Quad, enters_beyond, runs_near};

/// A leg past the whole box, level or upright (`$is_level`), at any height or place beside it, for corners in either order round the box and any distances in sixteenths. It goes into the box grown by a distance
/// exactly where it lies nearer to the box than that, and it runs near the box exactly where it lies nearer than the distance of its own axis: a leg just that far off does neither.
macro_rules! a_leg_past_the_box_is_near_it_within_the_distance {
    ($name:ident, $is_level:expr) => {
        #[kani::proof]
        #[kani::unwind(6)]
        #[kani::stub(f64::hypot, along_an_axis)]
        fn $name() {
            let is_level: bool = $is_level;
            let (at, off): (i8, (u8, u8)) = kani::any();
            let place = units(i32::from(at));
            let (a, b) = if is_level { ((-1.0, place), (1.0, place)) } else { ((place, 1.0), (place, -1.0)) };
            let quad = if kani::any() { BOX } else { [BOX[3], BOX[2], BOX[1], BOX[0]] };
            let half = if is_level { 6 } else { 8 };
            let is_within = |off: u8| i32::from(at).abs() < half + i32::from(off);
            let (level, upright) = (units(i32::from(off.0)), units(i32::from(off.1)));
            assert!(enters_beyond(a, b, &quad, level) == is_within(off.0));
            assert!(runs_near(a, b, &quad, (level, upright)) == is_within(if is_level { off.1 } else { off.0 }));
            kani::cover!((i32::from(at) == half) & (off.0 == 0), "a leg along a side");
            kani::cover!((i32::from(at) == -half - 3) & (off.0 == 3), "a leg on the edge of the grown box");
        }
    };
}

/// The box of 1 by 0.75 whose middle is at 0, 0.
const BOX: Quad = [(-0.5, -0.375), (0.5, -0.375), (0.5, 0.375), (-0.5, 0.375)];

a_leg_past_the_box_is_near_it_within_the_distance!(a_level_leg_past_the_box_is_near_it_within_the_distance, true);
a_leg_past_the_box_is_near_it_within_the_distance!(an_upright_leg_past_the_box_is_near_it_within_the_distance, false);

fn units(v: i32) -> f64 {
    f64::from(v) / 16.0
}

/// The length of a way that is level or upright.
#[expect(dead_code, reason = "the stand-in for `f64::hypot`: only `kani::stub` names it")]
fn along_an_axis(x: f64, y: f64) -> f64 {
    assert!(x == 0.0 || y == 0.0);
    x.abs() + y.abs()
}
