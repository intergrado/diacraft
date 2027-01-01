//! The colors that the marks of a fill pattern are painted in: the two fill colors of the shape that wears it stand for black and white.

use diacraft_color::Rgba;

/// The two fill colors of a shape that wears a fill pattern, each with its own transparency in its alpha.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TileColours {
    /// `FillForegnd`: what the white fills of the pattern take.
    pub first: Rgba,
    /// `FillBkgnd`: what the black fills and lines of the pattern take.
    pub second: Rgba,
}

/// Which mark a color paints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mark {
    Fill,
    Line,
}

impl TileColours {
    /// What a mark whose own color is `own` is painted in: black is the shape's second color, white in a fill its first, and every other color stays. The transparency
    /// of the mark is laid over the color it is given.
    pub(crate) fn of(self, own: Rgba, mark: Mark) -> Rgba {
        let from = match (own.r, own.g, own.b, mark) {
            (0, 0, 0, _) => self.second,
            (255, 255, 255, Mark::Fill) => self.first,
            _ => return own,
        };
        let a = u8::try_from(u16::from(own.a) * u16::from(from.a) / 255).unwrap_or(u8::MAX);
        Rgba { a, ..from }
    }
}
