//! What a stencil's sheet is asked to look like.

use diacraft_color::Rgba;

use crate::stencil::Units;

/// What a stencil's sheet is asked to look like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SheetOptions {
    /// How many tiles a row holds.
    pub columns: u32,
    /// The side of a tile in pixels, at scale 1.
    pub tile: u32,
    /// Whether each tile has its master's name under it.
    pub names: bool,
    /// How many pixels of the picture stand for one at scale 1.
    pub scale: f64,
    /// The units of the blank drawing the masters are dropped into.
    pub units: Units,
    /// The colour behind the tiles and names; `None` leaves the picture transparent.
    pub paper: Option<Rgba>,
}

impl Default for SheetOptions {
    fn default() -> SheetOptions {
        SheetOptions { columns: 8, tile: 96, names: true, scale: 1.0, units: Units::Us, paper: Some(Rgba::WHITE) }
    }
}
