//! Where a master dropped among tiles goes.

use egui::{Pos2, Rect};

/// The place, from 0 to the count of `tiles` (rows of them in reading order), of a drop at `pointer`: before the tile whose left half is under it, else after the last tile of its row;
/// below the last row, the end. The gap above a row belongs to the row. A tile or a pointer that is not a number still gives a place in that range.
pub(super) fn place_among(tiles: &[Rect], pointer: Pos2) -> usize {
    let Some(first) = tiles.iter().position(|tile| pointer.y < tile.bottom()) else { return tiles.len() };
    let row = tiles.get(first..).unwrap_or_default();
    let top = row.first().map_or(0.0, |tile| tile.top());
    let in_row = row.iter().take_while(|tile| (tile.top() - top).abs() < 0.5).count();
    let before = row.iter().take(in_row).position(|tile| pointer.x < tile.center().x);
    first + before.unwrap_or(in_row)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/shapes_window/place_among/tests.rs"]
mod tests;
