//! What a route needs to know of one end of a connector.

use crate::draw::line_end::LineEnd;
use crate::draw::route::{Dir, P};
use crate::draw::route_clear;

/// What a route needs to know of one end of a connector: the way it leaves, the box of the shape it is glued to (in the frame of the connector's parent, where the end cells are), and whether that shape has a connection point that an end may stand on.
#[derive(Clone, Debug, Default)]
pub(in crate::draw) struct EndFacts {
    pub(in crate::draw) dir: Option<Dir>,
    /// `None` too for an end glued to a point of a connector or a line, which its route goes round nothing of.
    pub(in crate::draw) quad: Option<route_clear::Quad>,
    /// Where the route leaves the box for a point that stands inside it, in the same frame (`inner_point.rs`): the route is made from there.
    pub(in crate::draw) side: Option<P>,
    /// The end is glued to the whole of its shape (`ToPart` 3): a way past other shapes may leave from the middle of any side of the shape's box (item 5).
    pub(in crate::draw) whole: bool,
    pub(in crate::draw) has_points: bool,
    /// The connection point of each side that has one, with the way out there, for an end on the whole of a shape that takes a line at its points only (`ShapeFixedCode` 64): a way past
    /// other shapes may leave from these alone.
    pub(in crate::draw) only_at: Option<Vec<(P, Dir)>>,
    /// The end is glued to a point of a connector or a line: the ways it may leave by, and what its route may not run along.
    pub(in crate::draw) line: Option<LineEnd>,
}
