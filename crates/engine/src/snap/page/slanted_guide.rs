//! A guide at an angle, as a snap reads it from the page.

use super::super::index::P;

/// A guide that lies along no axis: the line through `at` that runs at `angle`. No shape is pulled to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlantedGuide {
    /// The guide shape's `ID`.
    pub id: u32,
    /// A point of the line, in paper inches.
    pub at: P,
    /// Its pin, the place it turns about and moves by, in paper inches.
    pub pin: P,
    /// The direction the line runs in, in radians (`atan2` of the guide's own x axis carried to the page).
    pub angle: f64,
}

impl SlantedGuide {
    /// The place on the line nearest `p`: the foot of the square line from there.
    pub fn foot(&self, p: P) -> P {
        let (sin, cos) = self.angle.sin_cos();
        let along = (p.0 - self.at.0) * cos + (p.1 - self.at.1) * sin;
        (self.at.0 + along * cos, self.at.1 + along * sin)
    }

    /// How far `p` is from the line.
    pub fn off(&self, p: P) -> f64 {
        let (sin, cos) = self.angle.sin_cos();
        ((p.1 - self.at.1) * cos - (p.0 - self.at.0) * sin).abs()
    }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/snap/page/slanted_guide/kani_proofs.rs"]
mod kani_proofs;
