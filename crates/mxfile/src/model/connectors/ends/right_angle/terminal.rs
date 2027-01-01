//! What one end of a right-angle connector is to draw.io's bends: a shape, or a place.

use super::body::Body;
use crate::read::geom::{Pt, Rect};

/// What one end of a right-angle connector is to draw.io's bends.
pub(super) struct Terminal {
    /// The shape the end names, a floating end or a fixed one.
    pub(super) shape: Option<Body>,
    /// The end has no place of its own yet: it floats on `shape`.
    pub(super) floating: bool,
    /// The end's own place: of a fixed end, a free one or one on a connector; the centre of the shape for a floating one.
    pub(super) at: Pt,
}

impl Terminal {
    /// The box the bends are worked out against: of a floating end the shape before its rotation, else no size at the end's place.
    pub(super) fn route_box(&self) -> Rect {
        match self.shape {
            Some(shape) if self.floating => shape.rect,
            _ => Rect { x: self.at.x, y: self.at.y, width: 0.0, height: 0.0 },
        }
    }

    /// The centre the bends and the ends are level or in line with: of a floating end the shape's routing centre, else the end's own place.
    pub(super) fn routing_centre(&self) -> Pt {
        match self.shape {
            Some(shape) if self.floating => shape.routing_centre,
            _ => self.at,
        }
    }
}
