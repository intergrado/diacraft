//! Work tallies for tests: the segments `tangent` was asked about, so that a test can hold the walk in from the ends of a path to a count, and the rows of `Tabs`
//! sections found by their keys for the stops of a text (`diacraft_doc::work::rows_merged` counts those of a section that is merged), and the pieces of a line looked at to aim a mark.

thread_local! {
    static TANGENTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static TAB_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static AIM_PIECES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Counts a segment `tangent` was asked about.
pub(crate) fn tangent_asked() {
    TANGENTS.with(|c| c.set(c.get() + 1));
}

/// Sets the count back to zero.
pub(crate) fn reset_tangents() {
    TANGENTS.with(|c| c.set(0));
}

/// How many segments `tangent` was asked about.
pub(crate) fn tangents() -> usize {
    TANGENTS.with(std::cell::Cell::get)
}

/// Counts `rows` rows of a `Tabs` section found by their keys for the stops of a text.
pub(crate) fn tab_rows_read(rows: usize) {
    TAB_ROWS.with(|c| c.set(c.get() + rows));
}

/// How many rows of `Tabs` sections this thread has found by their keys.
pub(crate) fn tab_rows() -> usize {
    TAB_ROWS.with(std::cell::Cell::get)
}

/// Counts a piece of a line looked at to aim a mark or to find where its line is cut.
pub(crate) fn aim_piece() {
    AIM_PIECES.with(|c| c.set(c.get() + 1));
}

/// Sets the count of the pieces looked at back to zero.
pub(crate) fn reset_aim_pieces() {
    AIM_PIECES.with(|c| c.set(0));
}

/// How many pieces of a line this thread has looked at to aim its marks.
pub(crate) fn aim_pieces() -> usize {
    AIM_PIECES.with(std::cell::Cell::get)
}
