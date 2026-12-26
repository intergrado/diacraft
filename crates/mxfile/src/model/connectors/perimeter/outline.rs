//! An outline in the shape's own box: px from its top-left corner, y down.

use super::nearest;
use crate::model::connectors::points::WITHIN;
use crate::read::geom::Pt;

/// An outline in the shape's own box: px from its top-left corner, y down.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::model) enum Outline {
    /// The whole box.
    Rect,
    /// A part of the box, a box itself: its top-left corner and its size. An end aims from its middle, not from the box's.
    Part { x: f64, y: f64, w: f64, h: f64 },
    /// A line from a point to a point, which an end lies on where it is nearest to what it aims at.
    Stem { from: Pt, to: Pt },
    /// An ellipse about the box's centre with these half-axes.
    Ellipse { rx: f64, ry: f64 },
    /// A closed polygon: its corners, the last joined to the first.
    Poly(Vec<Pt>),
}

impl Outline {
    /// How many pieces the outline has: the steps a crossing walks, charged by the caller.
    pub(in crate::model) fn size(&self) -> usize {
        match self {
            Outline::Rect | Outline::Part { .. } | Outline::Stem { .. } | Outline::Ellipse { .. } => 4,
            Outline::Poly(points) => points.len(),
        }
    }

    /// Whether `p`, a place in the shape's own box, is on the stem: as near to it as an end is to the row it is glued to. Never for any other outline.
    pub(in crate::model) fn stem_holds(&self, p: Pt) -> bool {
        let Outline::Stem { from, to } = *self else { return false };
        let at = nearest(from, to, p);
        (at.x - p.x).hypot(at.y - p.y) <= WITHIN
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/mxfile/src/model/connectors/perimeter/outline/tests.rs"]
mod tests;
