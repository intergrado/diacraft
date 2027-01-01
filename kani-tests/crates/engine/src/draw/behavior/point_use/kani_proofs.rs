//! Kani harness of what the flags of a `ShapeFixedCode` say of a shape's connection points ([`PointUse::from_flags`]).

use super::PointUse;

/// Only the flags 32 and 64 count, and 32 goes before 64: for each of the 256 values.
#[kani::proof]
fn two_flags_say_how_the_points_are_used() {
    let held: u8 = kani::any();
    let said = PointUse::from_flags(held);
    assert!((said == PointUse::Ignored) == (held % 64 >= 32));
    assert!((said == PointUse::Only) == (held % 64 < 32 && held % 128 >= 64));
    assert!((said == PointUse::Free) == (held % 128 < 32));
    kani::cover!((said == PointUse::Ignored) & (held % 128 >= 96), "both flags");
}
