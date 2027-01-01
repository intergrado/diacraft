//! The routes of the edge styles (S-R30, S-R58, S-R64 and S-R65), as draw.io draws them: it
//! works out the bends of a route first, and each floating end lies where the line from the bend next to it meets the outline.
//!
//! * **`orthogonalEdgeStyle` with no waypoints** ([`orth`]): a pen's moves from one jetty line to the other.
//! * **`elbowEdgeStyle`, `sideToSideEdgeStyle` and `topToBottomEdgeStyle`** ([`middle`]): a middle leg and two outer legs, through the first waypoint alone.
//! * **`orthogonalEdgeStyle` with waypoints and `segmentEdgeStyle`** ([`segments`]): legs level and upright by turns through the waypoints.
//! * **`entityRelationEdgeStyle`** ([`relation`]): a level stub out of each end and one line between.
//! * **`isometricEdgeStyle`** ([`isometric`]): legs along two axes 30 degrees off the level.
//! * **`sequenceEdgeStyle`** ([`sequence`]): a message's level line.
//!
//! A connector of no edge style (`noEdgeStyle=1`) is straight through its waypoints, and a loop has bends of its own ([`looped`](super::looped)).

mod bends;
mod body;
mod drawn_route;
mod isometric;
mod middle;
mod orth;
mod place;
mod relation;
mod segments;
mod sequence;
mod tenth;
mod terminal;
mod tidy;
mod way;

pub use drawn_route::{EndBox, orthogonal_route};

use super::Conn;
use crate::model::connectors::route::{has_edge_style, straight_between_fixed};
use crate::style::Key;
pub(super) use bends::Bends;
use terminal::Terminal;
use way::Way;

/// Two places are level or upright with each other when they are this near, in px.
const IN_LINE: f64 = 1.0e-6;

/// How draw.io works out the bends of a right-angle connector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RightAngle {
    /// `orthogonalEdgeStyle` with no waypoints.
    Orthogonal,
    /// `orthogonalEdgeStyle` with waypoints, and `segmentEdgeStyle`.
    Segments,
    /// A middle leg: upright with the outer legs level (side to side), or level (top to bottom). `overruled` when the first waypoint can change which.
    Middle { top_to_bottom: bool, overruled: bool },
    /// `entityRelationEdgeStyle`.
    EntityRelation,
    /// `isometricEdgeStyle`.
    Isometric,
    /// `sequenceEdgeStyle`.
    Sequence,
}

impl RightAngle {
    /// The kind of `conn`: `None` for one with no edge style of these, for a loop, and for one draw.io draws straight between two fixed points of one shape. Its style is
    /// walked for `noEdgeStyle` only when its edge style is one of them.
    pub(super) fn of(conn: &Conn<'_>) -> Option<RightAngle> {
        let style = conn.style;
        let kind = match style.text(Key::EdgeStyle)? {
            "orthogonalEdgeStyle" if conn.mids.is_empty() => RightAngle::Orthogonal,
            "orthogonalEdgeStyle" | "segmentEdgeStyle" => RightAngle::Segments,
            "elbowEdgeStyle" => RightAngle::Middle { top_to_bottom: style.text(Key::Elbow) == Some("vertical"), overruled: true },
            "sideToSideEdgeStyle" => RightAngle::Middle { top_to_bottom: false, overruled: false },
            "topToBottomEdgeStyle" => RightAngle::Middle { top_to_bottom: true, overruled: false },
            "entityRelationEdgeStyle" => RightAngle::EntityRelation,
            "isometricEdgeStyle" => RightAngle::Isometric,
            "sequenceEdgeStyle" => RightAngle::Sequence,
            _ => return None,
        };
        let direct = straight_between_fixed(style, conn.same_shape(), conn.mids.len());
        (!conn.looped && !direct && has_edge_style(style)).then_some(kind)
    }

    /// Whether the connector reads a `portConstraint` side.
    pub(super) fn reads_sides(self) -> bool {
        matches!(self, RightAngle::Orthogonal | RightAngle::EntityRelation)
    }
}
