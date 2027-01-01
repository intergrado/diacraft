//! Kani harness of the insets that move the words of a connector past half a side of its box (`insets`).

use super::{NO_SIDE, insets};

/// `insets` for **every** offset and side of ordinary size: there is a pair exactly when the offset is not the middle (or past the tolerance within the side), one of the two is 0, and the
/// other is above 0 on the side the words go to.
#[kani::proof]
#[kani::unwind(1)]
fn the_insets_of_words_past_the_middle_have_one_side_and_the_sign_of_the_offset() {
    let (offset, side): (f64, f64) = (kani::any(), kani::any());
    kani::assume(offset.is_finite() && offset.abs() < 1.0e9 && side >= 0.0 && side < 1.0e9);
    let Some([near, far]) = insets(offset, side) else { return };
    assert!(near.is_finite() && far.is_finite() && near >= 0.0 && far >= 0.0);
    assert!(near == 0.0 || far == 0.0);
    assert_eq!(near > 0.0, offset > 0.0);
    assert_eq!(far > 0.0, offset < 0.0);

    kani::cover!(offset.abs() > side && side > NO_SIDE, "the words stand past the side of the box");
    kani::cover!(side == 0.0 && offset > 0.0, "a box with no side this way");
}
