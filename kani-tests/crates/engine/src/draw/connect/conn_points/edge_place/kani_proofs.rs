//! Kani harnesses of the share of a box that a place on its edge is written as: it is a number a cell can hold, or there is none and the plain length is written.
//!
//! The quotient of 0 by a box of no size is no number, which Kani's own check reports; a unit test holds that there is no share then.

use super::*;

/// The most a size is in these harnesses, in drawing units: far past a page of 10^6 inches at any scale.
const LARGE: f64 = 1.0e11;

/// [`share`], for **every** finite place and every size but the 0 of both: a share is finite and never -0, and a box of no size has none.
#[kani::proof]
fn a_share_of_a_box_is_a_finite_number_or_none() {
    let (value, size): (f64, f64) = (kani::any(), kani::any());
    kani::assume(value.is_finite() && size.is_finite() && !(value == 0.0 && size == 0.0));
    let got = share(value, size);
    if let Some(share) = got {
        assert!(share.is_finite() && size != 0.0);
        assert!(share != 0.0 || share.is_sign_positive());
    }
    if value == 0.0 {
        assert!(got == Some(0.0));
    }
    kani::cover!(got.is_none() & (size != 0.0), "a share too large for a cell");
    kani::cover!((got == Some(0.0)) & (value < 0.0), "a place a hair before the box");
}

/// [`on_share`], for **every** finite place and every size up to 10^11 but the 0 of both: a finite place, the place itself for a box of no size.
#[kani::proof]
fn the_place_of_a_share_is_finite_and_the_place_itself_for_a_box_of_no_size() {
    let (value, size): (f64, f64) = (kani::any(), kani::any());
    kani::assume(value.is_finite() && size.abs() <= LARGE && !(value == 0.0 && size == 0.0));
    let place = on_share(value, size);
    assert!(place.is_finite());
    assert!(size != 0.0 || place == value);
    kani::cover!((size > 1.0) & (place != value), "a place that the twelve places move");
}
