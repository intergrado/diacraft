//! The size class of a line end: the class of the drawing whose mark is nearest in size to the source editor's head.
//!
//! The editor's heads have a fixed length in pixels whatever the width of the line, a circle's diameter excepted, and a head on a short piece of its line is
//! shorter. A mark of the drawing is a multiple of `S`, which is its class's base plus the line's weight.
use diacraft_doc::line_end_sizes::BASES_PT;

/// Points in a scene pixel, which is 1/96 inch.
const PT_PER_PX: f64 = 0.75;
/// A head is never measured as less than this many pixels, so that the ratio of two sizes is always defined.
const LEAST_PX: f64 = 0.01;

/// What the source editor draws a head as, and the part of the drawing's mark it is compared with.
#[derive(Debug, Clone, Copy)]
pub(crate) struct HeadSize {
    /// The length the editor gives the head, px.
    length: f64,
    /// The most of the last piece of its line that the head takes.
    share: f64,
    /// What is compared, as the editor draws it.
    drawn: Drawn,
    /// The same size of the drawing's mark, in units of `S`.
    factor: f64,
}

/// What of a head is compared.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Drawn {
    /// A size of `0` px at the full length, shrinking with the length.
    Scaled(f64),
    /// A circle's width: the length less 2 px and the outline of a stroke width on each side.
    Circle,
}

impl HeadSize {
    pub(crate) const fn new(length: f64, share: f64, drawn: Drawn, factor: f64) -> HeadSize {
        HeadSize { length, share, drawn, factor }
    }

    /// The class of a line end on a piece of line `piece_px` long, of a `strokeWidth` of `stroke_px`, which the drawing draws `weight_px` wide.
    pub(crate) fn class(&self, piece_px: f64, stroke_px: f64, weight_px: f64) -> u8 {
        let length = self.length.min(piece_px * self.share);
        let px = match self.drawn {
            Drawn::Scaled(full) => full * length / self.length,
            Drawn::Circle => length - 2. + 2. * stroke_px,
        };
        let theirs = px.max(LEAST_PX) * PT_PER_PX;
        let off = |base: f64| (self.factor * (base + weight_px * PT_PER_PX) / theirs).ln().abs();
        (0u8..).zip(BASES_PT).min_by(|a, b| off(a.1).total_cmp(&off(b.1))).map_or(2, |(class, _)| class)
    }
}
