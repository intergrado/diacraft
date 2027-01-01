//! What the harnesses of the lines of a page take for its lengths ([`Spacing`]), and a Kani harness of its least leg.

use super::{Axis, Spacing};

/// A blank page of one drawing unit to an inch, one with wider spaces and longer legs up and down than across, or a plan of a quarter inch to the foot: each with a color scheme or with none. The numbers are
/// plain ones, so that a harness has no product of two that are not told.
impl kani::Arbitrary for Spacing {
    fn any() -> Spacing {
        let (per_inch, avenue, node) = match kani::any::<u8>() % 3 {
            0 => (1.0, (0.375, 0.375), (0.125, 0.125)),
            1 => (1.0, (0.25, 1.0), (0.0625, 0.25)),
            _ => (48.0, (18.0, 18.0), (6.0, 6.0)),
        };
        Spacing { per_inch, avenue, node, shape_size: (per_inch / 4.0, per_inch / 4.0), has_scheme: kani::any() }
    }
}

/// The least leg of a page is never shorter than the page's own Connector to shape, and it is that where the page has no color scheme.
#[kani::proof]
fn the_least_leg_is_the_connector_to_shape_or_longer() {
    let page: Spacing = kani::any();
    let (across, up) = page.least_leg();
    let own = (page.own_leg(Axis::X), page.own_leg(Axis::Y));
    assert!(own.0 > 0.0 && own.1 > 0.0 && across >= own.0 && up >= own.1);
    assert!(page.has_scheme() || (across, up) == own);
    kani::cover!((across > own.0) & (up == own.1), "a scheme that makes the leg across longer alone");
}
