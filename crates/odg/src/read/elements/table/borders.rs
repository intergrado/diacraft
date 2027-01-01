//! The lines of a table: one line for each piece of an edge, none inside a merged cell, and one pen for each look.

mod pens;
mod side;

pub(super) use self::side::Side;

use self::pens::Pens;
use self::side::strokes;
use crate::table::{Axis, Pen};

/// The sides of a cell, in the order of its lines.
pub(super) const LEFT: usize = 0;
pub(super) const TOP: usize = 1;
pub(super) const RIGHT: usize = 2;
pub(super) const BOTTOM: usize = 3;

/// The grid as the lines see it: its size, the cell of each place and the lines each cell states, left, top, right, bottom.
pub(super) struct Places<'a> {
    pub rows: usize,
    pub columns: usize,
    pub owner: &'a [usize],
    pub sides: &'a [[Option<Side>; 4]],
}

impl Places<'_> {
    /// The cell at a place, when the place is in the grid.
    fn cell(&self, row: Option<usize>, column: Option<usize>) -> Option<usize> {
        let (row, column) = (row?, column?);
        (row < self.rows && column < self.columns).then(|| self.owner.get(row * self.columns + column).copied()).flatten()
    }

    /// One piece of an edge between `earlier` (its side `its`) and `later` (its side `other`): nothing inside a merged cell.
    fn piece(&self, pens: &mut Pens, (earlier, its): (Option<usize>, usize), (later, other): (Option<usize>, usize), at: (Axis, u32, u32)) {
        let side = |cell: Option<usize>, side: usize| self.sides.get(cell?)?.get(side)?.as_ref();
        let (first, second) = (side(earlier, its), side(later, other));
        let weigh = |s: Option<&Side>| s.map(|s| (s.total(), s.line.double));
        let Some(late) = shown((earlier, weigh(first)), (later, weigh(second))) else { return };
        let Some((winner, toward)) = (if late { second.map(|s| (s, 1.0)) } else { first.map(|s| (s, -1.0)) }) else { return };
        for stroke in strokes(winner, toward) {
            pens.add(winner, at, stroke);
        }
    }

    /// The pens of the table, each with its runs: the edges across first, then the edges down.
    pub(super) fn pens(&self) -> Vec<Pen> {
        let mut pens = Pens::default();
        let narrow = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        for edge in 0..=self.rows {
            for column in 0..self.columns {
                let above = self.cell(edge.checked_sub(1), Some(column));
                let below = self.cell(Some(edge), Some(column));
                self.piece(&mut pens, (above, BOTTOM), (below, TOP), (Axis::Across, narrow(edge), narrow(column)));
            }
        }
        for edge in 0..=self.columns {
            for row in 0..self.rows {
                let left = self.cell(Some(row), edge.checked_sub(1));
                let right = self.cell(Some(row), Some(edge));
                self.piece(&mut pens, (left, RIGHT), (right, LEFT), (Axis::Down, narrow(edge), narrow(row)));
            }
        }
        pens.pens
    }
}

/// The line a piece of an edge shows between two places, each its cell and the line that cell states there: none inside one cell, else as [`later_wins`] says.
pub(super) fn shown((earlier, first): (Option<usize>, Option<(i64, bool)>), (later, second): (Option<usize>, Option<(i64, bool)>)) -> Option<bool> {
    if earlier == later { None } else { later_wins(first, second) }
}

/// Which of two neighbours' lines an edge shows: `Some(true)` for the later, right or lower, cell's. Each is its total width and whether it is double.
pub(super) fn later_wins(earlier: Option<(i64, bool)>, later: Option<(i64, bool)>) -> Option<bool> {
    match (earlier, later) {
        (None, None) => None,
        (Some(_), None) => Some(false),
        (None, Some(_)) => Some(true),
        (Some(a), Some(b)) if a.0 != b.0 => Some(b.0 > a.0),
        (Some(a), Some(b)) => Some(a.1 || !b.1),
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/elements/table/borders/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/odg/src/read/elements/table/borders/kani_proofs.rs"]
mod kani_proofs;
