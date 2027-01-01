//! The shape of one end of a right-angle connector, as draw.io's bends see it.

use crate::model::connectors::perimeter::Xf;
use crate::read::geom::{Pt, Rect};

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

impl Body {
    /// What another connector is to a route that ends on it: a shape that fills `rect`, neither turned nor mirrored.
    pub(super) fn boxed(rect: Rect) -> Body {
        let centre = rect.centre();
        Body { xf: Xf { centre, w: rect.width, h: rect.height, rotation: 0.0, flip: (false, false) }, rect, routing_centre: centre }
    }
}
