//! The spaces, indents and line height of the paragraph being built.

use super::builder::Builder;
use super::line_height::LineHeight;
use super::room::{MOST_PX, Room};
use crate::html::ParaSpace;

/// The line height a paragraph has when nothing says otherwise, as a share of the size of its letters (`SpLine` -1.2).
const PLAIN_LINE: f64 = 1.2;

/// What the paragraph being built is measured by.
#[derive(Debug, Clone, Copy)]
pub(super) struct Measure {
    /// The room of the block its first words are in.
    pub(super) room: Room,
    /// The space above its first words.
    pub(super) before: f64,
    /// The width of the mark of a list that starts it.
    pub(super) mark: Option<f64>,
    /// The largest size of its letters, and the tallest line height of its runs.
    pub(super) largest: f64,
    pub(super) tallest: f64,
    /// The tallest line height given as a plain number, for a paste: a factor that no size changes.
    pub(super) factor: f64,
}

impl Builder<'_, '_, '_> {
    /// Takes into the paragraph's measure the run that was just opened.
    pub(super) fn measure_run(&mut self) {
        let size = self.stack.last().and_then(|f| f.fmt.size_px).or(self.root.size_px).unwrap_or(self.base_px);
        let line = self.room().line;
        self.measure.largest = self.measure.largest.max(size);
        if self.pasting.is_some() {
            match line {
                LineHeight::Share(share) => self.measure.factor = self.measure.factor.max(share),
                LineHeight::Px(_) => self.measure.tallest = self.measure.tallest.max(line.px(size)),
            }
        } else {
            self.measure.tallest = self.measure.tallest.max(line.px(size));
        }
    }

    /// The spaces, indents and line height of the paragraph, when it ends.
    pub(super) fn space_of_paragraph(&self) -> ParaSpace {
        let m = self.measure;
        let first = m.mark.map_or(m.room.first, |hang| if m.room.inside { 0.0 } else { -hang });
        // A paragraph with no words is as high as its block.
        let (largest, tallest) = if self.cur.runs.is_empty() { (m.room.size, 0.0) } else { (m.largest, m.tallest) };
        let size = if largest > 0.0 { largest } else { m.room.size };
        let line = if self.pasting.is_some() { paste_line(m, size, tallest) } else { spline(tallest.max(m.room.floor), size) };
        ParaSpace { before: m.before, after: 0.0, left: m.room.left, right: m.room.right, first, line }
    }
}

/// `SpLine` for a paste: a plain number is a factor of the size of any letters, however large, and a length is a height divided by `size`.
fn paste_line(m: Measure, size: f64, tallest: f64) -> Option<f64> {
    let (mut factor, mut height) = match m.room.line {
        LineHeight::Share(share) => (share, 0.0),
        LineHeight::Px(px) => (0.0, px),
    };
    factor = factor.max(m.factor);
    height = height.max(tallest);
    if size > 0.0 && factor * size >= height { of_share(factor) } else { spline(height, size) }
}

/// `SpLine` for a line of `height` px of letters of `size` px: the share of the size ([`of_share`]), and `None` for letters of no size.
fn spline(height: f64, size: f64) -> Option<f64> {
    if size <= 0.0 {
        return None;
    }
    of_share(height.min(MOST_PX) / size)
}

/// `SpLine` for a line `share` times as high as its letters: the share in millionths, negative, and `None` for the plain 1.2 and for one past what a number holds, as of letters next to no size.
fn of_share(share: f64) -> Option<f64> {
    let share = (share * 1e6).round() / 1e6;
    (share.is_finite() && (share - PLAIN_LINE).abs() > 1e-9).then(|| -share.max(0.01))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/html/label/paragraph/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/mxfile/src/html/label/paragraph/kani_proofs.rs"]
mod kani_proofs;
