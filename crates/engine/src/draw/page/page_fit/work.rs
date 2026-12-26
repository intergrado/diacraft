//! What one look of Auto Size at the shapes of a page may still spend on the routes of its connectors.

use crate::snap::geometry::Budget;

use super::MAX_GROWTH_ROWS;

/// The work left of a look, and whether it left a route undrawn.
pub(super) struct Work {
    /// For the routes drawn in full.
    pub(super) budget: Budget,
    /// The rows that may be read of the routes too costly for that.
    pub(super) rows_left: usize,
    /// A connector was measured by the corners of its route, or by its frame, for what drawing it costs.
    pub(super) cut: bool,
}

impl Work {
    pub(super) fn new() -> Work {
        Work { budget: Budget::page(), rows_left: MAX_GROWTH_ROWS, cut: false }
    }
}
