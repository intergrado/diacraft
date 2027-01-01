//! The shapes of a page or master of a drawing, beside a page that is read a run of shapes at a time.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Shape, ShapeList};

use super::{Twins, Walk};

/// The shapes of a page or master of a drawing, to be put in the place of the equal ones of a page that is read a run of shapes at a time. A run is shared as
/// [`hold_shapes_once`](super::hold_shapes_once) shares a page that is read whole, so that no more than a run of the page is ever held twice.
pub struct HeldShapes<'h> {
    held: &'h ShapeList,
    /// The shapes by their `ID`, the first of a repeated one: made once, at the first shape that has another `ID` than the one in its place.
    by_id: Option<HashMap<u32, &'h Arc<Shape>>>,
}

impl<'h> HeldShapes<'h> {
    /// The shapes `held` of a page or master.
    #[must_use]
    pub fn new(held: &'h ShapeList) -> HeldShapes<'h> {
        HeldShapes { held, by_id: None }
    }

    /// Puts the held shapes in the place of the equal ones of `run`, the shapes that were read from the place `at` of their list on, and gives the sheets and sections it put in the place of others.
    #[must_use]
    pub fn hold_run(&mut self, run: &mut [Arc<Shape>], at: usize) -> Twins {
        let mut twins = Twins::default();
        let mut walk = Walk { twins: Some(&mut twins) };
        for (shape, place) in run.iter_mut().zip(at..) {
            if let Some(other) = self.beside(shape.id, place)
                && !Arc::ptr_eq(shape, other)
            {
                walk.shape(shape, other);
            }
        }
        twins
    }

    /// The held shape that a shape of this `ID` at `place` is compared with: the one in the same place, and where another stands there the first of that `ID`.
    fn beside(&mut self, id: u32, place: usize) -> Option<&'h Arc<Shape>> {
        let held = self.held;
        held.get(place)
            .filter(|other| other.id == id)
            .or_else(|| self.by_id.get_or_insert_with(|| held.iter().rev().map(|other| (other.id, other)).collect()).get(&id).copied())
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/sheetxml/src/model/one_copy/held_shapes/tests.rs"]
mod tests;
