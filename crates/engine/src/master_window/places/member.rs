//! The cells of a place and a size that a shape holds of its own.

use diacraft_doc::{CellName, Shape};

use super::{CELLS, Held};

/// The cells of a shape that a drop gives a member, in the order of [`CELLS`].
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Member {
    pub(super) cells: [Option<Held>; CELLS.len()],
}

impl Member {
    /// What `shape`, a member of the group `group`, holds of its own.
    pub(super) fn of(shape: &Shape, group: u32) -> Member {
        let cells = CELLS.map(|(name, _, _)| Held::of(shape.sheet.cells.get(&CellName::new(name)), group));
        Member { cells }
    }

    /// What the cell number `at` of [`CELLS`] holds.
    pub(super) fn cell(&self, at: usize) -> Option<&Held> {
        self.cells.get(at).and_then(Option::as_ref)
    }

    /// The number of the cell number `at` of [`CELLS`], if it holds one.
    pub(super) fn number(&self, at: usize) -> Option<f64> {
        self.cell(at).map(Held::number)
    }

    /// Whether the shape is a line: a drop gives a line its ends.
    pub(super) fn is_line(&self) -> bool {
        self.cell(super::BEGIN_X).is_some()
    }
}
