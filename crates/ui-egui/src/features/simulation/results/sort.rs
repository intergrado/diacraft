//! Which column a table is sorted by, and which way.

use diacraft_engine::simulation::Column;

/// A table sorted by one of its columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Sort {
    pub column: Column,
    pub is_descending: bool,
}

impl Sort {
    /// What a press on the heading of `column` makes of `before`: up, then down, then the order of the process again.
    pub(super) fn pressed(before: Option<Sort>, column: Column) -> Option<Sort> {
        match before {
            Some(sort) if sort.column == column && sort.is_descending => None,
            Some(sort) if sort.column == column => Some(Sort { column, is_descending: true }),
            _ => Some(Sort { column, is_descending: false }),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/simulation/results/sort/tests.rs"]
mod tests;
