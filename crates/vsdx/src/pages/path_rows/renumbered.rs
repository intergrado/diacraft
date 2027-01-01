//! The paths that a save gives other numbers, and the number that each of their rows gets.

use std::collections::HashMap;

use diacraft_doc::Resolver;

use super::{Given, PathAt};

/// The paths of a drawing that are written with other numbers.
pub(super) struct Renumbered<'d> {
    pub(super) resolver: Resolver<'d>,
    pub(super) paths: HashMap<PathAt, Given>,
}

impl Renumbered<'_> {
    /// The number that the row `row` of the path `at` is written with, or `None` where it keeps its own. A shape on a page that holds no such path shows its master's.
    pub(super) fn after(&self, at: PathAt, row: u32) -> Option<u32> {
        if let Some(given) = self.paths.get(&at) {
            return given.numbers.after(row);
        }
        let step = self.resolver.master_step(&at.0).ok().flatten()?;
        self.paths.get(&(step.shape, at.1))?.numbers.after(row)
    }
}
