//! The axes of the box that a set of shapes is stretched by: the page's, or the page's turned by the box's angle.

use crate::draw::route::P;

/// The page turned back by the angle of the box, about the page's corner, so that the box is square in it.
#[derive(Clone, Copy, Debug)]
pub(super) struct BoxAxes {
    angle: f64,
    sin: f64,
    cos: f64,
}

impl BoxAxes {
    /// The axes turned counterclockwise by `angle` radians from the page's. An angle of 0 leaves every point as it is, to the last bit.
    pub(super) fn turned(angle: f64) -> BoxAxes {
        let (sin, cos) = angle.sin_cos();
        BoxAxes { angle, sin, cos }
    }

    /// The angle of the box on the page, in radians.
    pub(super) fn angle(self) -> f64 {
        self.angle
    }

    /// The page point `p` in the box's axes.
    pub(super) fn to_box(self, p: P) -> P {
        (p.0 * self.cos + p.1 * self.sin, p.1 * self.cos - p.0 * self.sin)
    }

    /// The point `p` of the box's axes on the page.
    pub(super) fn to_page(self, p: P) -> P {
        (p.0 * self.cos - p.1 * self.sin, p.0 * self.sin + p.1 * self.cos)
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/place/scale/box_axes/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/place/scale/box_axes/kani_proofs.rs"]
mod kani_proofs;
