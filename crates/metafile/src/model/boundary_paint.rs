//! The paint of a path gradient whose shape and colours no ellipse has.

use std::sync::Arc;

use super::{Boundary, RadialPaint};
use crate::geom::P;
use crate::nest;
use crate::xf::Xf;

/// The colours of a path-gradient brush, by its boundary, placed in the frame.
#[derive(Clone, Debug, PartialEq)]
pub struct BoundaryPaint {
    /// Shared by every item that is filled by the same brush.
    pub boundary: Arc<Boundary>,
    /// The way from the brush's space to the frame, which can be turned round: a point (x, y) goes to (`a`·x + `c`·y + `e`, `b`·x + `d`·y + `f`), in
    /// the order `a` to `f`.
    pub basis: [f64; 6],
}

impl BoundaryPaint {
    /// The ellipse in the boundary's box, from the centre's colour to that of the boundary's first point: for what can use no more.
    #[must_use]
    pub fn nearest_radial(&self) -> RadialPaint {
        nest::radial(&Xf::from_array(self.basis), &self.boundary.nearest)
    }

    /// The colour at a point of the frame.
    #[must_use]
    pub fn colour_at(&self, at: P) -> [u8; 4] {
        match Xf::from_array(self.basis).inverse() {
            Some(back) => self.boundary.colour_at(back.apply(at)),
            None => self.boundary.center_color,
        }
    }
}
