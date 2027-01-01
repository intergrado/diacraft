//! Kani harness of the units a copy writes a length in: whatever length a file gives, twips and points stay inside the 100 inches a length of text may be.

use super::*;

/// [`twips`] and [`points`], for **every** length: at most 144,000 twips and 7,200 points either way, on the length's own side of 0, and 0 for a length that is no finite number.
#[kani::proof]
fn a_length_of_any_number_is_at_most_100_inches_in_twips_and_in_points() {
    let inches: f64 = kani::any();
    let (twips, points) = (twips(inches), points(inches));
    assert!(twips >= -144_000 && twips <= 144_000);
    assert!(points >= -7_200.0 && points <= 7_200.0);
    if !inches.is_finite() {
        assert!(twips == 0 && points == 0.0);
    } else if inches >= 0.0 {
        assert!(twips >= 0 && points >= 0.0);
    } else {
        assert!(twips <= 0 && points <= 0.0);
    }
    assert!(inches != 0.5 || (twips == 720 && points == 36.0));
    kani::cover!((twips == 144_000) & (inches > 1.0e300), "a length far past the most");
    kani::cover!(inches.is_nan(), "no number");
}
