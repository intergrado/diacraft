//! The picture of a set of shapes that a website page shows: a grid of tiles, each with its shape's name under it, in a picture of a fixed width.
//! The maker of the pictures draws them in one of these ways, and the maker of the pages works out a picture's size from the number of its shapes,
//! with the same function.

/// The most bytes a picture's file may take: a page of the website loads the pictures of all its stencils.
pub const MAX_BYTES: usize = 30_000;

/// The width of every picture, in pixels.
pub const WIDTH: u32 = 640;

/// How many pixels of the picture stand for one of a tile's side at scale 1.
pub const SCALE: u32 = 2;

/// The ways of drawing, from the largest tiles to the smallest: each fills [`WIDTH`].
pub const STEPS: [Step; 6] = [
    Step { columns: 4, tile: 80 },
    Step { columns: 5, tile: 64 },
    Step { columns: 8, tile: 40 },
    Step { columns: 10, tile: 32 },
    Step { columns: 16, tile: 20 },
    Step { columns: 20, tile: 16 },
];

/// The most shapes each step but the last is the first choice for.
const MOST_SHAPES: [usize; 5] = [12, 24, 40, 64, 80];

/// A way of drawing a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    /// How many tiles a row holds.
    pub columns: u32,
    /// The side of a tile at scale 1.
    pub tile: u32,
}

/// The index in [`STEPS`] of the way that is tried first for a picture of `shapes` shapes: the more shapes, the smaller the tiles.
pub fn first_step(shapes: usize) -> usize {
    MOST_SHAPES.iter().position(|most| shapes <= *most).unwrap_or(MOST_SHAPES.len())
}

/// The width and height in pixels of the picture of `shapes` shapes drawn the first way tried: what a page says of it, where the picture is not drawn
/// yet. A picture drawn with smaller tiles is lower.
pub fn first_size(shapes: usize) -> (u32, u32) {
    let step = STEPS.get(first_step(shapes)).copied().unwrap_or(STEPS[STEPS.len() - 1]);
    size(shapes, step)
}

/// The width and height in pixels of a picture of `shapes` shapes drawn `step`'s way. A height past what a number holds is [`u32::MAX`].
pub fn size(shapes: usize, step: Step) -> (u32, u32) {
    let columns = step.columns.max(1);
    let tile = step.tile.saturating_mul(SCALE);
    // Two lines of a name an eighth of the tile high, each line 1.2 of that, rounded up; and a little space under them.
    let name = tile.saturating_mul(3).div_ceil(10).saturating_add(tile / 24);
    let rows = shapes.div_ceil(usize::try_from(columns).unwrap_or(usize::MAX));
    let height = u32::try_from(rows).unwrap_or(u32::MAX).saturating_mul(tile.saturating_add(name));
    (columns.saturating_mul(tile), height)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/help/src/sheet/tests.rs"]
mod tests;
