//! How far a move goes, and the shapes that go along with it and that it does not name.

use super::{Gesture, Mode};
use crate::edit::geom::P;

impl Gesture {
    /// How far the shapes of a move go, where the drag lands. `None` for any other drag, for a press that is no drag yet and for a move that a group holds.
    pub(in crate::edit) fn moves_by(&self) -> Option<P> {
        (self.active && !self.held && matches!(self.mode, Mode::Move { .. })).then(|| self.move_delta())
    }

    /// The shapes that go along with the ones a move or a copy takes: the members of a container, the items of a list, a callout, what stands on a timeline. The engine says which when it reads
    /// where the drag puts each shape (`holds.rs`).
    pub(in crate::edit) fn along(&self) -> &[u32] {
        self.holds.as_ref().map_or(&[], |(_, holds)| holds.along())
    }

    /// Where an inch to the right and an inch up take each end of the line `id`, when a `GUARD` lets them go different ways; `None` for a shape that goes as one.
    pub(in crate::edit) fn line_ends(&self, id: u32) -> Option<[[P; 2]; 2]> {
        self.holds.as_ref().and_then(|(_, holds)| holds.line_ends(id))
    }
}
