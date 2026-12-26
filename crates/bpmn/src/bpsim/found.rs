//! What a search of a file finds of simulation data, before any of it is copied.

use std::collections::HashSet;

use diacraft_container::xml::El;

use super::DATA;
use super::part::Part;

/// The simulation data of a file, where it stands.
#[derive(Debug, Default)]
pub(crate) struct Found<'a> {
    /// What is taken, in the order of the file.
    pub(super) parts: Vec<Part<'a>>,
    /// Why each of the others is not.
    pub(super) refused: Vec<&'static str>,
    /// The elements of BPSim that stand where its data is read, by where they are in memory.
    pub(super) places: HashSet<*const El>,
    /// The relationships that hold data, taken or not, by where they are in memory.
    pub(super) carriers: HashSet<*const El>,
}

impl Found<'_> {
    /// Whether `el` is of BPSim and stands where the data of a file is read, so that it is no other program's setting.
    pub(crate) fn is_at_its_place(&self, el: &El) -> bool {
        self.places.contains(&std::ptr::from_ref(el))
    }

    /// Whether `el` is data that is told of in words of its own, taken or not.
    pub(crate) fn is_data(&self, el: &El) -> bool {
        self.is_at_its_place(el) && el.local() == DATA
    }

    /// Whether the relationship `el` holds such data.
    pub(crate) fn is_in(&self, el: &El) -> bool {
        self.carriers.contains(&std::ptr::from_ref(el))
    }
}
