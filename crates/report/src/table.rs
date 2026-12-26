//! A table of columns, a header row and rows.

use crate::error::Error;
use crate::limits::MAX_COLUMNS;
use crate::run::Run;

/// A table. A row with too few cells is filled when the table is pushed; one with too many is refused.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Table {
    /// The columns.
    pub columns: Vec<Column>,
    /// The header row; empty for a table with none.
    pub header: Vec<Cell>,
    /// The rows under the header.
    pub rows: Vec<Vec<Cell>>,
    /// Whether the first column names its rows, as the header names the columns.
    pub row_heads: bool,
}

/// A column of a table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Column {
    /// The column's part of the table's width, against the other columns' parts. A table whose every column has a share above 0 is given those widths.
    pub share: u16,
    /// Where the column's text stands.
    pub align: Align,
}

/// Where a column's text stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    /// Against the left side.
    #[default]
    Left,
    /// In the middle.
    Center,
    /// Against the right side.
    Right,
}

/// A cell of a table.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cell {
    /// The text of the cell.
    pub runs: Vec<Run>,
}

impl Table {
    /// Refuses more columns than a table takes and a row with more cells than columns.
    pub(crate) fn check(&self) -> Result<(), Error> {
        if self.columns.len() > MAX_COLUMNS {
            return Err(Error::TooManyColumns);
        }
        let most = self.columns.len();
        if self.header.len() > most || self.rows.iter().any(|row| row.len() > most) {
            return Err(Error::RowTooLong);
        }
        Ok(())
    }

    /// The cells the table has when its short rows are filled.
    pub(crate) fn cells(&self) -> usize {
        self.columns.len().saturating_mul(self.rows.len().saturating_add(usize::from(!self.header.is_empty())))
    }

    /// The bytes of text of the cells.
    pub(crate) fn text_bytes(&self) -> usize {
        let cells = self.header.iter().chain(self.rows.iter().flatten());
        cells.flat_map(|cell| &cell.runs).fold(0, |sum, run| sum.saturating_add(run.bytes()))
    }

    /// Gives every row, and a header there is, a cell for each column.
    pub(crate) fn fill(&mut self) {
        let columns = self.columns.len();
        if !self.header.is_empty() {
            self.header.resize_with(columns, Cell::default);
        }
        for row in &mut self.rows {
            row.resize_with(columns, Cell::default);
        }
    }
}
