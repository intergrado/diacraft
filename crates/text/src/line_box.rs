//! The box one line takes in the stack: how tall it is, and how much of it stands over and under the baseline.
//!
//! A drawing measures its lines in one of two ways, and says which ([`BlockFormat::font_lines`](crate::BlockFormat::font_lines)). By the size of the
//! letters, `SpLine` is a multiple of the largest size on the line, of any character of it, and the baseline is three quarters down the box.
//! By the height of the font, `SpLine` is a multiple of the height of the faces on the line and the baseline is where they have it
//! ([`LineBox::by_font`]).

mod face_extent;
mod line_measure;

pub(crate) use face_extent::FaceExtent;
pub(crate) use line_measure::LineMeasure;

/// The most of a box under one height of the font that stands over the baseline, as a share of the box.
const TIGHT_ABOVE: f64 = 0.8;

/// The box one line takes in the stack, in inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LineBox {
    /// How tall the box is: what the stack adds up.
    pub height: f64,
    /// How far its top is over the baseline.
    pub above: f64,
    /// How far its bottom is under the baseline.
    pub below: f64,
}

impl LineBox {
    /// The box of a line measured by the size of its letters: `height` tall, the baseline three quarters down it.
    pub fn by_size(height: f64) -> LineBox {
        LineBox { height, above: 0.75 * height, below: 0.25 * height }
    }

    /// The box of a line measured by the height of its font. `sp_line` is a multiple of `tall` below 0, a distance above 0 and one height at 0.
    ///
    /// The room a box has beyond the height of the font is all over the letters, on the first line too: the descent is what stands under the baseline.
    /// A box with less than that height has four fifths of itself over the baseline, or the ascent where that is less.
    pub fn by_font(sp_line: f64, tall: FaceExtent) -> LineBox {
        let own = tall.ascent + tall.descent;
        let height = match sp_line {
            distance if distance > 0.0 => distance,
            multiple if multiple < 0.0 => -multiple * own,
            _ => own,
        };
        let tight = sp_line < 0.0 && sp_line > -1.0;
        let above = if tight { (TIGHT_ABOVE * height).min(tall.ascent) } else { height - tall.descent };
        LineBox { height, above, below: height - above }
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/text/src/line_box/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/text/src/line_box/kani_proofs.rs"]
mod kani_proofs;
