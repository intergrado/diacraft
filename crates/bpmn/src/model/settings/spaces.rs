//! A number for each namespace of the settings that are compared, and for each path to a setting inside technical details, so that a compared form holds the number and not the address or the
//! path, which may be long and stands once for thousands of names.

use std::collections::HashMap;

/// The numbers given so far. An address is read once for each place that it is written at, and known by that place after.
#[derive(Debug, Default)]
pub struct Spaces<'a> {
    at: HashMap<(*const u8, usize), usize>,
    of: HashMap<&'a str, usize>,
    /// The number of each path, by the number of the path before it and the name of its last element.
    steps: HashMap<(usize, &'a str), usize>,
}

impl<'a> Spaces<'a> {
    /// The number of `space`, the same for one address wherever it is written.
    pub(super) fn number(&mut self, space: &'a str) -> usize {
        let place = (space.as_ptr(), space.len());
        if let Some(number) = self.at.get(&place) {
            return *number;
        }
        let next = self.of.len();
        let number = *self.of.entry(space).or_insert(next);
        self.at.insert(place, number);
        number
    }

    /// The number of the path that goes on from the path `from`, 0 for none, through an element called `name`.
    pub(super) fn step(&mut self, from: usize, name: &'a str) -> usize {
        let next = self.steps.len().saturating_add(1);
        *self.steps.entry((from, name)).or_insert(next)
    }
}
