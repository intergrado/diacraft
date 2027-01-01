//! The line a cell states on one side, and how its strokes stand on the edge.

use crate::read::styling::styles::table_styles::Line;
use crate::read::values::units::HUNDREDTHS_PER_INCH;

/// How much wider than stated a line is drawn.
const DRAWN: f64 = 127.0 / 72.0;

/// The line a cell states on one side, with the three widths of a double line when it states them.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::read::elements::table) struct Side {
    pub line: Line,
    pub widths: Option<[i64; 3]>,
}

impl Side {
    /// The stated width of the whole line.
    pub(super) fn total(&self) -> i64 {
        match self.widths {
            Some(three) if self.line.double => three.iter().copied().fold(0, i64::saturating_add),
            _ => self.line.width,
        }
    }
}

/// The strokes of a line: how far each stands from the edge, inches, and how wide it is drawn. `toward` is -1 when the cell that states the line is above or left
/// of the edge, 1 when it is below or right: the inner stroke of a double line is toward it.
#[expect(clippy::cast_precision_loss, reason = "widths are at most ten million hundredths")]
pub(super) fn strokes(side: &Side, toward: f64) -> Vec<(f64, f64)> {
    let drawn = |stated: f64| stated * DRAWN / HUNDREDTHS_PER_INCH;
    if !side.line.double {
        return vec![(0.0, drawn(side.line.width as f64))];
    }
    let third = side.line.width as f64 / 3.0;
    let [inner, gap, outer] = side.widths.map_or([third; 3], |three| three.map(|w| w as f64));
    let (inner, gap, outer) = (drawn(inner), drawn(gap), drawn(outer));
    let half = (inner + gap + outer) / 2.0;
    vec![(toward * (half - inner / 2.0), inner), (-toward * (half - outer / 2.0), outer)]
}
