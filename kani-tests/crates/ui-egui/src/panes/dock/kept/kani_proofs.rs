//! A place or a size as the settings keep it (`tenths`).
//!
//! That each of the 200,001 tenths up to the largest size the settings read is written as it was read is held by a unit test, which goes over all of them.
use super::*;

/// `tenths` for **any** number, NaN and both infinities included: never NaN and never under 0, and a size the settings can read again (up to 20,000 points) stays one they can.
#[kani::proof]
fn a_size_is_kept_as_a_number_the_settings_read_again() {
    let points: f32 = kani::any();
    let kept = tenths(points);
    assert!(kept >= 0.0);
    assert!((points > 20_000.0) | (kept <= 20_000.0));
    assert!((points > 0.0) | (kept == 0.0));
    kani::cover!(points.is_nan() & (kept == 0.0), "a size that is no number");
    kani::cover!(kept == 20_000.0, "the largest");
    kani::cover!((points > 0.0) & (kept == 0.0), "less than a twentieth of a point");
}
