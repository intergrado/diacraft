//! Kani harness of the place on a guide at an angle that is nearest a point, and how far the point is from it. Kani takes any numbers from -1 to 1 for a sine and a cosine, so what
//! is proved holds for the real ones; that the place is on the line is held by unit tests.

use super::*;

/// The most a coordinate on a page is, in inches.
const FAR: f64 = 1.0e6;

fn any_place() -> P {
    let place: P = (kani::any(), kani::any());
    kani::assume(place.0 >= -FAR && place.0 <= FAR && place.1 >= -FAR && place.1 <= FAR);
    place
}

/// [`SlantedGuide::foot`] and [`SlantedGuide::off`], for **every** finite angle, line and point on a page: the foot is within ten times the page's reach, and the distance is a finite number
/// that is not below 0.
#[kani::proof]
fn the_foot_on_a_slanted_guide_is_a_place_and_the_distance_a_number() {
    let angle: f64 = kani::any();
    kani::assume(angle.is_finite());
    let guide = SlantedGuide { id: 1, at: any_place(), pin: (0.0, 0.0), angle };
    let p = any_place();
    let foot = guide.foot(p);
    assert!(foot.0.abs() <= 1.0e7 && foot.1.abs() <= 1.0e7);
    let off = guide.off(p);
    assert!(off >= 0.0 && off <= 1.0e7);
    kani::cover!(off > 1.0, "a point off the line");
}
