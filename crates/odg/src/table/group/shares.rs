//! Where the grid lines of a table lie, as shares of the sum of its tracks.

use super::super::Grid;

/// The grid lines of a table: how far each lies from the left and from the top, as a share of the sum of the shown widths or heights.
#[derive(Debug)]
pub(crate) struct Shares {
    /// One for each column line, from 0 to 1.
    columns: Vec<f64>,
    /// One for each row line, from 0 to 1.
    rows: Vec<f64>,
    /// The sum of the shown widths, in inches.
    pub width: f64,
    /// The sum of the shown heights, in inches.
    pub height: f64,
}

impl Shares {
    /// The lines of `grid`; `None` when its widths or its heights add up to nothing or to no number.
    pub fn new(grid: &Grid) -> Option<Shares> {
        let (columns, width) = lines(&grid.columns.shown)?;
        let (rows, height) = lines(&grid.rows.shown)?;
        Some(Shares { columns, rows, width, height })
    }

    /// The share of the width left of column line `line` (0 is the left edge); `None` past the last.
    pub fn column(&self, line: u32) -> Option<f64> {
        self.columns.get(usize::try_from(line).ok()?).copied()
    }

    /// The share of the height above row line `line` (0 is the top edge); `None` past the last.
    pub fn row(&self, line: u32) -> Option<f64> {
        self.rows.get(usize::try_from(line).ok()?).copied()
    }
}

/// The share of the sum before each track and at the end, and the sum.
fn lines(tracks: &[f64]) -> Option<(Vec<f64>, f64)> {
    let total: f64 = tracks.iter().sum();
    if !(total.is_finite() && total > 0.0) {
        return None;
    }
    let mut before = 0.0;
    let mut shares = Vec::with_capacity(tracks.len().saturating_add(1));
    shares.push(0.0);
    for track in tracks {
        before += track;
        shares.push((before / total).min(1.0));
    }
    // The last line is the edge itself, whatever the sums of the parts came to.
    if let Some(last) = shares.last_mut() {
        *last = 1.0;
    }
    Some((shares, total))
}
