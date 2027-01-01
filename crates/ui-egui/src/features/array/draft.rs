//! What the fields hold.

use diacraft_units::Unit;

use crate::panes::measure::length_text;

/// How many rows and how many columns the dialog opens with.
const START_ROWS: &str = "2";
const START_COLUMNS: &str = "3";

/// What the fields hold.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Draft {
    pub(super) rows: String,
    pub(super) columns: String,
    pub(super) row_spacing: String,
    pub(super) column_spacing: String,
    /// Between shape edges, else between shape centers.
    pub(super) edges: bool,
    pub(super) match_rotation: bool,
}

impl Draft {
    /// What the dialog opens with for a box `width` by `height` drawing inches: the rows spaced by the height and the columns by the width, written in `unit`.
    pub(super) fn starting(unit: Unit, width: f64, height: f64) -> Self {
        Self {
            rows: START_ROWS.to_owned(),
            columns: START_COLUMNS.to_owned(),
            row_spacing: length_text(height, unit),
            column_spacing: length_text(width, unit),
            edges: false,
            match_rotation: false,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/array/draft/tests.rs"]
mod tests;
