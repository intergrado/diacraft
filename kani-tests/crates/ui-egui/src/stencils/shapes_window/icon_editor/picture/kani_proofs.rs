//! Kani harness of the place of a point in an icon's picture.

use super::*;

/// [`place`], for **every** column and row: a place inside the picture that no other point has, and none for a point outside.
#[kani::proof]
fn a_point_of_the_picture_has_a_place_of_its_own_and_one_outside_has_none() {
    let (x, y): (i32, i32) = (kani::any(), kani::any());
    let side = SIDE as i32;
    let got = place(x, y);
    assert!(got.is_some() == (x >= 0 && x < side && y >= 0 && y < side));
    if let Some(at) = got {
        assert!(at < SIDE * SIDE && at % SIDE == x as usize && at / SIDE == y as usize);
    }
    kani::cover!(got == Some(SIDE * SIDE - 1), "the last point");
}
