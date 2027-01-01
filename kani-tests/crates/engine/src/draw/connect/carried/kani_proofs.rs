//! Kani harness of the share of a box that a place of a carried path is written as.

use super::*;

/// [`share`], for **every** place and size within 10^290: a finite share where the box has a size, and where it has none a 0 for a place at 0 and no share for any other.
#[kani::proof]
fn a_place_has_a_share_of_a_box_with_a_size_and_none_beside_a_box_without() {
    let (value, size): (f64, f64) = (kani::any(), kani::any());
    kani::assume(value.abs() <= 1.0e290 && size.abs() <= 1.0e290);
    let got = share(value, size);
    if size.abs() >= SAME {
        assert!(got.is_some_and(f64::is_finite));
        assert!(value != 0.0 || got == Some(0.0));
    } else {
        assert!(got == if value.abs() < SAME { Some(0.0) } else { None });
    }
    kani::cover!(got.is_none(), "a place beside a box of no size");
}
