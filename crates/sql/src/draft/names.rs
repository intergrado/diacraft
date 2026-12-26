//! Names, found letter for letter first and else in any letter case.

use std::collections::HashMap;

use crate::path::Name;

/// The names of things that have places, each found by hashing and never by comparing it with the others.
#[derive(Debug, Default)]
pub(crate) struct Names {
    exact: HashMap<String, Group>,
    folded: HashMap<String, Group>,
}

/// The places that share a name.
#[derive(Clone, Copy, Debug, Default)]
struct Group {
    count: usize,
    /// The places taken together bit by bit: the place itself when there is one, whatever came and went before.
    mixed: usize,
    /// The one whose name is not quoted.
    unquoted: Option<usize>,
}

impl Names {
    /// Adds `name` for `place`.
    pub(crate) fn add(&mut self, name: &str, quoted: bool, place: usize) {
        let folded = name.to_lowercase();
        for group in [self.exact.entry(name.to_owned()).or_default(), self.folded.entry(folded).or_default()] {
            group.count = group.count.saturating_add(1);
            group.mixed ^= place;
            if !quoted {
                group.unquoted = Some(place);
            }
        }
    }

    /// Takes away `name` of `place`, which was added.
    pub(crate) fn remove(&mut self, name: &str, place: usize) {
        for group in [self.exact.get_mut(name), self.folded.get_mut(&name.to_lowercase())].into_iter().flatten() {
            group.count = group.count.saturating_sub(1);
            group.mixed ^= place;
            group.unquoted = group.unquoted.filter(|unquoted| *unquoted != place);
        }
    }

    /// The place `name` refers to: the one that has it letter for letter, else the only one that has it in another letter case.
    pub(crate) fn find(&self, name: &str) -> Option<usize> {
        let one = |group: &Group| (group.count == 1).then_some(group.mixed);
        match self.exact.get(name).filter(|group| group.count > 0) {
            Some(group) => one(group),
            None => self.folded.get(&name.to_lowercase()).and_then(one),
        }
    }

    /// The place that a definition of `name` would make a second time: one of the same letters, or one in another letter case when neither name is quoted.
    pub(crate) fn defined(&self, name: &Name) -> Option<usize> {
        let exact = self.exact.get(&name.text).filter(|group| group.count > 0).map(|group| group.mixed);
        exact.or_else(|| self.folded.get(&name.text.to_lowercase()).filter(|_| !name.quoted)?.unquoted)
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sql/src/draft/names/tests.rs"]
mod tests;
