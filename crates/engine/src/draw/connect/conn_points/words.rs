//! The words of an edit of connection points (`connector.points_double` and `connector.points_halve`) that says why a shape or an edge was left as it was.

use super::{MAX_EDGES_PER_SHAPE, MAX_POINTS_PER_SHAPE};

/// A point of a curve that no formula places where the curve is.
pub(super) fn no_formula(id: u32) -> String {
    format!(
        crate::said!("shape {id}: a point of its curve cannot be written as a formula that calc places where the curve is: it was left as it was"),
        id = id
    )
}

/// A shape with more edges than a call on every edge reads.
pub(super) fn too_many_edges(id: u32) -> String {
    format!(
        crate::said!("shape {id} has more than {MAX_EDGES_PER_SHAPE} edges: a call on every edge skips it: name an edge"),
        id = id,
        MAX_EDGES_PER_SHAPE = MAX_EDGES_PER_SHAPE
    )
}

/// A shape that a doubling would give more connection points than a connector looks at.
pub(super) fn too_many_points(id: u32, after: u32) -> String {
    format!(
        crate::said!("shape {id} would have {after} connection points, past the {MAX_POINTS_PER_SHAPE} a connector looks at: it was left as it was"),
        id = id,
        after = after,
        MAX_POINTS_PER_SHAPE = MAX_POINTS_PER_SHAPE
    )
}

/// A shape whose connection points are numbered to the end of what a row can hold.
pub(super) fn numbered_past(id: u32) -> String {
    format!(crate::said!("shape {id}: its connection points are numbered past what a row can hold"), id = id)
}

/// A shape whose edge has been doubled as often as a marker can tell.
pub(super) fn no_generation_left(id: u32) -> String {
    format!(crate::said!("shape {id}: an edge's points are already of the newest generation a marker can hold"), id = id)
}

/// A shape with no points that a doubling made.
pub(super) fn nothing_made(id: u32) -> String {
    format!(crate::said!("shape {id}: nothing to halve: it has no points a doubling made"), id = id)
}

/// A connection point that GUARD keeps.
pub(super) fn guarded(point: u32, id: u32) -> String {
    format!(crate::said!("connection point {point} of shape {id} is guarded (GUARD) and was not changed"), point = point, id = id)
}

/// Edges too short for the points that a doubling would put on them; `least` and `min_gap` are in millimetres, as text.
pub(super) fn no_room(least: impl std::fmt::Display, min_gap: impl std::fmt::Display) -> String {
    format!(
        crate::said!("no edge has room: a doubling would put points {least} mm apart, under the minimum of {min_gap} mm (Options)"),
        least = least,
        min_gap = min_gap
    )
}

/// An edge with no points that a doubling made.
pub(super) fn nothing_to_halve() -> String {
    crate::said!("nothing to halve: the edge has no points a doubling made").to_owned()
}
