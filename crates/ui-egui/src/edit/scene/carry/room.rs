//! What the shapes of one page share, and how much is left of it: the vertices and bytes of constructors, and the looks into the text blocks of members that are not read as items.

use super::Spent;
use crate::edit::scene::{MAX_SHAPE_VERTICES, Shared, VERTEX_BYTES};

/// The most bytes of one `PolylineTo` constructor that a shape's room lets be read: more is refused whatever the page has left.
const SHAPE_CONSTRUCTOR_BYTES: usize = (MAX_SHAPE_VERTICES + 1) * VERTEX_BYTES;

/// What the shapes of one page share, and how much is left of it: the vertices and bytes of constructors, and the looks into the text blocks of members that are not read as items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Room {
    vertices: usize,
    bytes: usize,
    visits: usize,
}

impl Room {
    /// The room that is left in `shared`.
    pub(super) fn of(shared: &Shared) -> Room {
        Room { vertices: shared.polylines.vertices.get(), bytes: shared.polylines.bytes.get(), visits: shared.visits.get() }
    }

    pub(super) fn spent_to(self, end: Room) -> Spent {
        Spent {
            vertices: self.vertices.saturating_sub(end.vertices),
            bytes: self.bytes.saturating_sub(end.bytes),
            visits: self.visits.saturating_sub(end.visits),
        }
    }

    /// Whether the room that is left after a read that [`Took`](crate::edit::scene::carry::Took) says no limit of the page bound is still more than any limit could bind in a read of the same shape: the very read,
    /// then, whatever the room at its start.
    pub(super) fn spares(self, spent: &Spent) -> bool {
        self.vertices >= spent.vertices.saturating_add(MAX_SHAPE_VERTICES)
            && self.bytes >= spent.bytes.saturating_add(SHAPE_CONSTRUCTOR_BYTES)
            && self.visits > spent.visits
    }

    /// Whether what the page shares is as much as a read that left `self` could have been bound by none of: the room at the end of a read, for [`Took`](crate::edit::scene::carry::Took).
    pub(super) fn is_ample(self) -> bool {
        self.vertices >= MAX_SHAPE_VERTICES && self.bytes >= SHAPE_CONSTRUCTOR_BYTES && self.visits >= 1
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/scene/carry/room/tests.rs"]
mod tests;
