//! The angle a drag of the rotation handle gives (`stepped`).
//!
//! That the angle is a whole number of the step its distance from the pin allows, and the one nearest to the pointer, is held by `a_turn_comes_to_the_step_of_its_distance` of the unit tests.
use super::*;

/// The remainder of a turn over 360 degrees: any number from 0 to 360, 360 included, which a hair under 0 is rounded to. Kani does not model the float remainder.
fn any_remainder(_of: f64, by: f64) -> f64 {
    assert!(by == 360.0);
    let found: f64 = kani::any();
    kani::assume((0.0 <= found) & (found <= 360.0));
    found
}

/// `stepped` for **any** angle and **any** distance from the pin, NaN and both infinities included: an angle over -180 and up to 180 degrees.
#[kani::proof]
#[kani::stub(f64::rem_euclid, any_remainder)]
fn a_shape_is_turned_to_an_angle_of_one_turn() {
    let (raw, points): (f64, f64) = (kani::any(), kani::any());
    let found = stepped(raw, points);
    assert!((-180.0 < found) & (found <= 180.0));
    kani::cover!(raw.is_nan() & (found == 0.0), "no angle");
    kani::cover!((points > 300.0) & (found < 0.0), "a fine turn the other way");
}
