//! What the names of entries that some shapes say take in the note, for a reader that lets go of the shapes before it has the whole drawing.

use super::walk::Walk;
use super::{NAME_BYTES, is_object_frame};
use crate::parts::shape::{Shape, ShapeType};

/// The bytes that the note of a drawing takes for some of its shapes, at the most.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EntryBytes {
    /// For the names they say, which are noted where the drawing holds an entry that a shape could own.
    pub(super) names: usize,
    /// For the places of the objects among them.
    pub(super) objects: usize,
}

impl EntryBytes {
    /// Those of `shape`, a shape of a page, and of its members.
    pub fn of(shape: &Shape) -> EntryBytes {
        let mut sum = EntryBytes::default();
        let mut walk = Walk::new();
        for shape in std::iter::once(shape).chain(shape.children.walk().map(|(member, _)| &**member)) {
            // (A walk that does not come to its end makes no names.)
            let _ = walk.shape(shape, &mut |name| sum.names = sum.names.saturating_add(NAME_BYTES).saturating_add(name.len()));
            if shape.kind == ShapeType::Foreign && is_object_frame(shape) {
                sum.objects = sum.objects.saturating_add(NAME_BYTES);
            }
        }
        sum
    }

    /// Both of them.
    #[must_use]
    pub fn and(self, other: EntryBytes) -> EntryBytes {
        EntryBytes { names: self.names.saturating_add(other.names), objects: self.objects.saturating_add(other.objects) }
    }

    /// These without those of `other`.
    #[must_use]
    pub fn without(self, other: EntryBytes) -> EntryBytes {
        EntryBytes { names: self.names.saturating_sub(other.names), objects: self.objects.saturating_sub(other.objects) }
    }
}
