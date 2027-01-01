//! What a size on paper is in the px of a draw.io file, and back.
//!
//! In draw.io everything of a cell is in one kind of px, and `pageScale` changes the page alone: it is draw.io's print scale, and nothing on the page is measured by it. A page DiaCraft
//! wrote with a drawing scale says so, and there the model's two kinds of lengths part:
//! * **a length of the drawing** (a place, a side, a corner's radius, a lane's header) is in drawing units: a px is 0.01 inch of it at every scale;
//! * **a size on paper** (letters, a line's weight, a line end, a text's margins, a shadow's offset) is as large on paper however the page is scaled: a px is 0.01 inch of
//!   it over the page's drawing scale.
//!
//! Every size on paper is read and written through [`PaperScale`], and nothing else turns one into px or back.

use crate::limits::{MAX_PAGE_SCALE, MIN_PAGE_SCALE};
use crate::read::geom::PX_PER_IN;
use crate::write::selection::{fine, number, share};

/// The smallest and the largest letters, in inches on paper: 1 and 500 px on a page with no scale, draw.io's own range.
const LETTERS: (f64, f64) = (0.01, 5.0);

/// The scale of one page, between the px of its cells and sizes on paper.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaperScale {
    /// The px of the file that are an inch on paper.
    px_per_inch: f64,
}

impl PaperScale {
    /// The scale of a page whose `pageScale` is `scale`, held to the range a file's is. A number that is none is 1.
    pub fn of(scale: f64) -> PaperScale {
        let scale = if scale.is_nan() { 1.0 } else { scale.clamp(MIN_PAGE_SCALE, MAX_PAGE_SCALE) };
        PaperScale { px_per_inch: PX_PER_IN * scale }
    }

    /// The scale of a page that is written with the `pageScale` `scale`: the number as the file holds it, so that a reader of the file finds each size again.
    pub fn as_written(scale: f64) -> PaperScale {
        PaperScale::of(if scale.is_finite() { share(scale).parse().unwrap_or(1.0) } else { 1.0 })
    }

    /// The inches on paper that `px` of the file are: 0 for a number that is none, or whose inches are none.
    pub fn inches(self, px: f64) -> f64 {
        finite(px / self.px_per_inch)
    }

    /// The px of the file that `inches` on paper are: 0 for a number that is none, or whose px are none.
    pub fn px(self, inches: f64) -> f64 {
        finite(inches * self.px_per_inch)
    }

    /// The size of letters of `px`, held to draw.io's range on paper, in px of the file.
    pub fn letters(self, px: f64) -> f64 {
        finite(px).clamp(self.px(LETTERS.0), self.px(LETTERS.1))
    }

    /// `px`, a size on paper, as the file holds it (W-R10): to a hundredth of a px, and on a page that enlarges its drawing, where that is much of a size, to five decimals.
    pub fn number(self, px: f64) -> String {
        if self.px_per_inch < PX_PER_IN { fine(px) } else { number(px) }
    }
}

impl Default for PaperScale {
    /// A page with no scale.
    fn default() -> PaperScale {
        PaperScale::of(1.0)
    }
}

/// `n`, or 0 when it is no finite number.
fn finite(n: f64) -> f64 {
    if n.is_finite() { n } else { 0.0 }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/mxfile/src/paper_scale/tests.rs"]
mod tests;
