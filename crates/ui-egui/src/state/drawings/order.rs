//! The open drawings in the order the row shows them, and in the order they were in front.

use super::id::DrawingId;

/// The most drawings open at once.
pub(crate) const MOST_DRAWINGS: usize = 20;

/// The open drawings. The row and the stack always hold the same drawings, each once.
#[derive(Debug, Default)]
pub(crate) struct Order {
    /// The drawings as the row shows them, from the left.
    row: Vec<DrawingId>,
    /// The drawings from the back to the front: the last is the one in front.
    stack: Vec<DrawingId>,
}

impl Order {
    /// Puts a drawing at the end of the row and in front. `false`, and nothing changes, when it is open already or [`MOST_DRAWINGS`]
    /// are.
    pub(crate) fn add(&mut self, id: DrawingId) -> bool {
        if self.len() >= MOST_DRAWINGS || self.contains(id) {
            return false;
        }
        self.row.push(id);
        self.stack.push(id);
        true
    }

    /// Puts an open drawing in front; the row stays. `false` when it is not open.
    pub(crate) fn bring_to_front(&mut self, id: DrawingId) -> bool {
        if !self.contains(id) {
            return false;
        }
        self.stack.retain(|open| *open != id);
        self.stack.push(id);
        true
    }

    /// Moves an open drawing in the row to `place`, counted among the others; a place past the end is the end. Who is in front stays.
    /// `false` when it is not open.
    pub(crate) fn move_to(&mut self, id: DrawingId, place: usize) -> bool {
        let Some(at) = self.row.iter().position(|open| *open == id) else { return false };
        let moved = self.row.remove(at);
        self.row.insert(place.min(self.row.len()), moved);
        true
    }

    /// Takes a drawing out. Answers the drawing that is in front from then on: when the closed one was in front, the one that was
    /// in front before it, and otherwise the one in front already. `None` when no drawing is left.
    pub(crate) fn remove(&mut self, id: DrawingId) -> Option<DrawingId> {
        self.row.retain(|open| *open != id);
        self.stack.retain(|open| *open != id);
        self.front()
    }

    /// The drawing in front; `None` with no drawing open.
    pub(crate) fn front(&self) -> Option<DrawingId> {
        self.stack.last().copied()
    }

    /// The drawings as the row shows them, from the left.
    pub(crate) fn ids(&self) -> &[DrawingId] {
        &self.row
    }

    /// Whether the drawing is open.
    pub(crate) fn contains(&self, id: DrawingId) -> bool {
        self.row.contains(&id)
    }

    /// How many drawings are open.
    pub(crate) fn len(&self) -> usize {
        self.row.len()
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/state/drawings/order/tests.rs"]
mod tests;
