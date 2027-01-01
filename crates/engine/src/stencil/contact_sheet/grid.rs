//! Where each tile of a sheet stands, and how big the picture is.

use diacraft_render::limits::{MAX_VIEW_PIXELS, MAX_VIEW_SIDE};

use super::fit::pixels;
use super::{MAX_MASTERS, SheetOptions};
use crate::draw::Problem;

/// How many lines of a name a tile has room for.
pub(super) const NAME_LINES: u8 = 2;

/// The name's size under a tile as a share of the tile's side: 9 pt at the default tile of 96 pixels.
pub(super) const NAME_PER_TILE: f64 = 1.0 / 8.0;

/// The height of a line of a name as a share of its size.
const LINE: f64 = 1.2;

/// Where the tiles of a sheet stand, in pixels of the picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Grid {
    columns: u32,
    /// The side of a tile.
    tile: u32,
    /// The height of the name under a tile; 0 without names.
    name: u32,
    rows: u32,
}

impl Grid {
    /// The grid of `masters` tiles. A size past what a number holds stays at the most it holds, and the limits refuse it.
    pub(super) fn of(masters: usize, options: &SheetOptions) -> Grid {
        let columns = options.columns.max(1);
        let tile = tile_pixels(options);
        let name = if options.names { name_pixels(tile) } else { 0 };
        let rows = u32::try_from(masters.div_ceil(usize::try_from(columns).unwrap_or(usize::MAX))).unwrap_or(u32::MAX);
        Grid { columns, tile, name, rows }
    }

    /// The width and height of the picture.
    fn size(self) -> (u64, u64) {
        let width = u64::from(self.columns).saturating_mul(u64::from(self.tile));
        let height = u64::from(self.rows).saturating_mul(u64::from(self.tile.saturating_add(self.name)));
        (width, height)
    }

    /// The upper left corner and the side of the tile `index`.
    pub(super) fn tile_at(self, index: usize) -> (u32, u32, u32) {
        let index = u32::try_from(index).unwrap_or(u32::MAX);
        let (column, row) = (index % self.columns, index / self.columns);
        (column.saturating_mul(self.tile), row.saturating_mul(self.tile.saturating_add(self.name)), self.tile)
    }

    /// The upper left corner, width and height of the name under the tile `index`.
    pub(super) fn name_at(self, index: usize) -> (u32, u32, u32, u32) {
        let (x, y, side) = self.tile_at(index);
        (x, y.saturating_add(side), side, self.name)
    }

    /// The picture's size, or words with the numbers for a sheet that is past a limit.
    pub(super) fn check(self, masters: usize) -> Result<(u32, u32), Problem> {
        if masters == 0 {
            return Err(Problem::failed("the stencil has no shape to draw"));
        }
        if masters > MAX_MASTERS {
            return Err(Problem::failed(format!("the stencil has {masters} shapes: a sheet takes at most {MAX_MASTERS}")));
        }
        let (width, height) = self.size();
        let side = u64::from(MAX_VIEW_SIDE);
        if width > side || height > side {
            // i18n: The sheet is a picture of all the shapes of a stencil, not a ShapeSheet and not paper.
            return Err(Problem::failed(format!("the sheet would be {width} by {height} pixels: a picture is at most {side} pixels a side")));
        }
        if width.saturating_mul(height) > MAX_VIEW_PIXELS {
            // i18n: The sheet is a picture of all the shapes of a stencil, not a ShapeSheet and not paper.
            return Err(Problem::failed(format!("the sheet would be {width} by {height} pixels: a picture holds at most {MAX_VIEW_PIXELS} pixels")));
        }
        match (u32::try_from(width), u32::try_from(height)) {
            (Ok(width), Ok(height)) => Ok((width, height)),
            // i18n: The sheet is a picture of all the shapes of a stencil, not a ShapeSheet and not paper.
            _ => Err(Problem::failed("the sheet is too large to draw")),
        }
    }
}

/// The width and height of the picture of `masters` tiles, in pixels. A size past what a number holds is [`u32::MAX`].
pub fn size_for(masters: usize, options: &SheetOptions) -> (u32, u32) {
    let (width, height) = Grid::of(masters, options).size();
    (u32::try_from(width).unwrap_or(u32::MAX), u32::try_from(height).unwrap_or(u32::MAX))
}

/// The side of a tile in the picture's pixels.
fn tile_pixels(options: &SheetOptions) -> u32 {
    pixels((f64::from(options.tile) * options.scale).round())
}

/// The room for a name under a tile of `tile` pixels: its lines, and a little space under them.
fn name_pixels(tile: u32) -> u32 {
    let lines = (f64::from(tile) * NAME_PER_TILE * LINE * f64::from(NAME_LINES)).ceil();
    pixels(lines).saturating_add(tile / 24)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/contact_sheet/grid/tests.rs"]
mod tests;
