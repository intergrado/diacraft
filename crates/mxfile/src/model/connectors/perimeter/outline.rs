//! An outline in the shape's own box: px from its top-left corner, y down.

use super::nearest::nearest;
use crate::model::connectors::points::WITHIN;
use crate::read::geom::Pt;
use crate::style::Direction;

/// An outline in the shape's own box: px from its top-left corner, y down.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::model) enum Outline {
    /// The whole box.
    Rect,
    /// The whole box, and an end on it is always in line.
    Bar,
    /// No line at all: every end is at the middle of the box.
    Middle,
    /// A part of the box, a box itself: its top-left corner and its size. An end aims from its middle, not from the box's. An end in line with `tail` or its root is on that
    /// line; an empty one has no tail.
    Part { x: f64, y: f64, w: f64, h: f64, tail: Vec<Pt> },
    /// A line from a point to a point, which an end lies on where it is nearest to what it aims at.
    Stem { from: Pt, to: Pt },
    /// An ellipse about the box's centre with these half-axes.
    Ellipse { rx: f64, ry: f64 },
    /// The rhombus through the middles of the sides.
    Rhombus,
    /// The triangle with its tip on the side that the direction names.
    Triangle(Direction),
    /// The middle line of the box, level or `upright`, with the end this far to the side of the aim.
    Backbone { upright: bool, off: f64 },
    /// The painted outline of a cloud, and the ellipse where a line misses it: the corners.
    Cloud(Vec<Pt>),
    /// A closed polygon: its corners, the last joined to the first.
    Poly(Vec<Pt>),
}

impl Outline {
    /// How many pieces the outline has: the steps a crossing walks, charged by the caller.
    pub(in crate::model) fn size(&self) -> usize {
        match self {
            Outline::Poly(points) | Outline::Cloud(points) => points.len(),
            Outline::Part { tail, .. } => tail.len().saturating_add(4),
            _ => 4,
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
