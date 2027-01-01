//! Kani proof that a whole number of eighths of a unit is counted exactly ([`times_in`]), from 1 to `u32::MAX`.

use super::super::times_in;

/// An eighth of a unit, a pitch that a ruler or a grid in halves has.
const EIGHTH: f64 = 0.125;

/// [`times_in`] of an eighth of a unit, for **every** whole count `m` from 1 to `u32::MAX`: `m` eighths are `m` times an eighth, exactly.
#[kani::proof]
fn every_whole_count_of_eighths_is_counted_exactly() {
    let m: u32 = kani::any();
    kani::assume(m >= 1);
    assert!(times_in(EIGHTH, f64::from(m) * EIGHTH) == Some(m));
    kani::cover!(m == u32::MAX, "the largest count");
}
