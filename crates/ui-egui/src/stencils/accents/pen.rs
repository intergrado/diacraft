//! How wide a line a tile's outlines are drawn with.

use crate::window::icons::STENCIL_STROKE_WIDTH;

/// How wide a line a tile's outlines are drawn with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pen {
    #[default]
    Plain,
    /// For a figure whose lines stand so close that they would melt into one another.
    Thin,
    /// For a figure that is one thick ring.
    Heavy,
}

impl Pen {
    /// The width of the line, in points.
    pub(crate) fn width(self) -> f32 {
        match self {
            Pen::Plain => STENCIL_STROKE_WIDTH,
            Pen::Thin => 0.7,
            Pen::Heavy => STENCIL_STROKE_WIDTH * 2.0,
        }
    }
}
