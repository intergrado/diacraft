//! Kani harness of the least width of the last phase of a structure.

use super::*;

/// [`last_floor`], for **every** finite span and every least width from 0: at most the least, and the least itself unless the phase was thinner and had a width.
#[kani::proof]
fn the_last_phase_may_be_no_thinner_than_the_least_or_than_it_was() {
    let (near, far, least): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
    kani::assume(near.is_finite() && far.is_finite() && least.is_finite() && least >= 0.0);
    let floor = last_floor(&Span { near, far }, least);
    assert!(floor >= 0.0 && floor <= least);
    assert!(least == 0.0 || floor > 0.0);
    assert!(floor == least || near < far);
    kani::cover!(floor < least, "a phase that was thinner");
    kani::cover!((far < near) & (least > 0.0), "a phase that ends before it begins");
}
