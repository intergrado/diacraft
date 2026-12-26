//! The shapes that go along with a move and that it does not name.

use super::Gesture;

impl Gesture {
    /// The shapes that go along with the ones a move takes: what stands on a timeline, and the parts of a Gantt chart whose frame is moved. The engine says which when it reads the move locks of the
    /// drag; a copy-drag has none.
    pub(in crate::edit) fn along(&self) -> &[u32] {
        self.holds.as_ref().map_or(&[], |(_, holds)| holds.along())
    }
}
