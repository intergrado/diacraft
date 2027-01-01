//! A set of rows of a section, as the formulas of a drawing name them.

use std::collections::BTreeSet;

/// Some rows of a section, or all of them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct RowSet {
    all: bool,
    some: BTreeSet<u32>,
}

impl RowSet {
    pub(super) fn is_empty(&self) -> bool {
        !self.all && self.some.is_empty()
    }

    /// Adds the row `ix`, or every row for `None`.
    pub(super) fn add(&mut self, ix: Option<u32>) {
        match ix {
            Some(ix) => {
                self.some.insert(ix);
            }
            None => self.all = true,
        }
    }

    pub(super) fn add_all_of(&mut self, other: &RowSet) {
        self.all = self.all || other.all;
        self.some.extend(&other.some);
    }

    /// Whether one of the rows `moved` is among these. (It is looked at by them, and not by the rows of this set: a drawing can name many, and asks for every shape.)
    pub(super) fn holds_one_of(&self, moved: &BTreeSet<u32>) -> bool {
        moved.iter().any(|ix| self.all || self.some.contains(ix))
    }
}
