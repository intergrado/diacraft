//! Work tallies as shipped: nothing is counted.

/// Counts a segment `tangent` was asked about.
pub(crate) fn tangent_asked() {}

/// Counts a piece of a line looked at to aim a mark on a curve.
pub(crate) fn aim_piece() {}

/// Counts `rows` rows of a `Tabs` section found by their keys for the stops of a text.
pub(crate) fn tab_rows_read(_rows: usize) {}
