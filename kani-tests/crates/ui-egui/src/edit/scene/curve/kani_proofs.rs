//! Kani proof that the look that passes a curve over is sound, for one of the two ways of the page (the other is asked of the same function, `past`): a number farther than the reach outside the
//! stretch from `lo` to `hi` is at least the reach away from every number of the stretch.
//!
//! **What the bound leaves out:** the numbers are whole ones from -32,768 to 32,767, so nothing is said of numbers with a part, of larger ones or of ones that are no number.

use super::past;

/// A whole number of the grid.
fn any_number() -> f64 {
    f64::from(kani::any::<i16>())
}

#[kani::proof]
fn a_number_past_a_stretch_is_farther_than_the_reach_from_all_of_it() {
    let (lo, hi, at, tol) = (any_number(), any_number(), any_number(), any_number());
    let inside = any_number();
    kani::assume(lo <= inside && inside <= hi && tol >= 0.0);
    let passed = past(lo, hi, at, tol);
    if passed {
        assert!((inside - at).abs() >= tol);
    }
    kani::cover!(passed, "a place that is passed over");
}
