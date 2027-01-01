//! The shift of a whole diagram brings its least place to 0 or more.

use super::shift_for;

/// Far past every place of a file, whose places end at 10^6. Every whole number up to it is exact in a real.
const FARTHEST: f64 = 1e15;

/// Any least place and any other: the shift is a whole number, it leaves neither below 0, and no smaller whole number does.
#[kani::proof]
fn the_shift_is_the_least_whole_number_that_leaves_nothing_below_zero() {
    let (least, other): (f64, f64) = (kani::any(), kani::any());
    kani::assume(least.abs() <= FARTHEST && other.abs() <= FARTHEST && least <= other);
    let shift = shift_for(least);
    assert!((0.0..=FARTHEST).contains(&shift) && (shift as i64) as f64 == shift);
    assert!(least + shift >= 0.0 && other + shift >= 0.0);
    if least < 0.0 {
        assert!(shift - 1.0 < -least);
    } else {
        assert!(shift == 0.0);
    }
    kani::cover!(shift > 0.0 && shift != -least, "a place between two whole numbers");
    kani::cover!(shift == 0.0, "nothing to move");
}
