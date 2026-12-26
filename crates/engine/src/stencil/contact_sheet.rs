//! A stencil drawn as one picture: each master the Shapes window shows in a tile of its own, with its name under it.
//!
//! [`draw`] drops each master alone into a blank drawing, finds where its ink is and fits it into its tile. [`size_for`] is the picture's size, which
//! is held to the limits of a picture export before anything is drawn. The pictures of the templates are fitted by the same maths ([`fitted_view`]).

mod canvas;
mod draw;
mod fit;
mod grid;
mod labels;
mod masters;
mod sheet_options;

pub use draw::draw;
pub use fit::{Ink, fitted_view, ink_in, probe_ppi};
pub use grid::size_for;
pub use masters::{nearest_ids, shapes_of};
pub use sheet_options::SheetOptions;

use diacraft_render::Rendered;
pub(in crate::stencil) use draw::whole;
pub(in crate::stencil) use fit::pixels;

/// The time the drawings of a sheet and of a template's pictures are made at, in seconds since 1970: 1 March 2027, 00:00 UTC. A calendar, a Gantt chart
/// or a timeline dropped takes today's date from the session's clock, so a caller pins the clock to this and the pictures are the same every day.
pub const MADE_AT: i64 = 1_803_859_200;

/// The most masters one sheet holds.
pub const MAX_MASTERS: usize = 2_000;

/// A stencil's sheet: the picture, where each master's tile is in it, and the masters that could not be drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    /// The picture, premultiplied RGBA. Its `skipped` is what the tiles' frames left out or drew by a stand-in.
    pub picture: Rendered,
    /// One for each master shown, in the stencil's order.
    pub tiles: Vec<Tile>,
    /// The masters whose tile is an empty frame.
    pub skipped: Vec<Skipped>,
}

/// Where one master's tile is in the picture, in pixels; its name stands under it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tile {
    /// The master's `ID` or key, as `stencil.list` has it.
    pub master: String,
    pub name: String,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// A master that could not be drawn, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skipped {
    pub master: String,
    pub name: String,
    pub why: String,
}
