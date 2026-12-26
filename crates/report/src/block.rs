//! A block of a report, one of a flat list.

use crate::error::Error;
use crate::picture::Picture;
use crate::run::Run;
use crate::table::{Cell, Table};
use crate::text_kind::TextKind;

/// One block of a report. The list of blocks is flat.
#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    /// A paragraph, heading, quote, code or list item.
    Text {
        /// What the text is.
        kind: TextKind,
        /// The text itself.
        runs: Vec<Run>,
    },
    /// A table.
    Table(Table),
    /// A picture, asked for by its number.
    Picture(Picture),
    /// A line across the page.
    Rule,
}

/// What a block takes of a report's limits, beside the block itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Cost {
    pub(crate) text: usize,
    pub(crate) cells: usize,
    pub(crate) pictures: usize,
}

impl Block {
    /// Refuses a block whose level, row or size a writer cannot take.
    pub(crate) fn check(&self) -> Result<(), Error> {
        match self {
            Self::Text { kind, .. } => kind.check(),
            Self::Table(table) => table.check(),
            Self::Picture(picture) => picture.check(),
            Self::Rule => Ok(()),
        }
    }

    /// The bytes of the block's letters and of the addresses of its links, as a report counts them against its limit.
    pub fn text_bytes(&self) -> usize {
        self.cost().text
    }

    /// The pieces the block is made of, each of which takes memory whatever its letters: the block, its runs, and a table's rows, cells and their runs.
    pub fn pieces(&self) -> usize {
        let count = |cells: &[Cell]| cells.iter().fold(cells.len(), |sum: usize, cell| sum.saturating_add(cell.runs.len()));
        let within = match self {
            Self::Text { runs, .. } => runs.len(),
            Self::Table(table) => table.rows.iter().fold(count(&table.header), |sum, row| sum.saturating_add(count(row)).saturating_add(1)),
            Self::Picture(picture) => picture.caption.len(),
            Self::Rule => 0,
        };
        within.saturating_add(1)
    }

    /// What the block takes of a report's limits.
    pub(crate) fn cost(&self) -> Cost {
        match self {
            Self::Text { runs, .. } => Cost { text: runs.iter().fold(0, |sum, run| sum.saturating_add(run.bytes())), ..Cost::default() },
            Self::Table(table) => Cost { text: table.text_bytes(), cells: table.cells(), ..Cost::default() },
            Self::Picture(picture) => Cost { text: picture.text_bytes(), pictures: 1, ..Cost::default() },
            Self::Rule => Cost::default(),
        }
    }

    /// Fills the short rows of a table.
    pub(crate) fn fill(&mut self) {
        if let Self::Table(table) = self {
            table.fill();
        }
    }
}
