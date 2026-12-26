//! What one end of a right-angle connector is to draw.io's bends: a shape, or a place.

use crate::model::connectors::perimeter::Xf;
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

/// Where the shape of an end is.
#[derive(Clone, Copy, Debug)]
pub(super) struct Body {
    /// Its box as it is turned on the page.
    pub(super) xf: Xf,
    /// Its box on the page before its rotation.
    pub(super) rect: Rect,
    /// Its routing centre.
    pub(super) routing_centre: Pt,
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

    /// The box of the rule for no waypoints: the upright box round the turned shape, or 1 by 1 px at a free end.
    pub(super) fn round_box(&self) -> Rect {
        match self.shape {
            Some(shape) => shape.xf.upright_box(),
            None => Rect { x: self.at.x, y: self.at.y, width: 1.0, height: 1.0 },
        }
    }

    /// What a side is chosen toward: the centre of the box of the rule for no waypoints, and the place itself for a free end.
    pub(super) fn centre(&self) -> Pt {
        self.shape.map_or(self.at, |shape| shape.xf.upright_box().centre())
    }
}
