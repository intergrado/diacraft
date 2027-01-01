//! What a save is told of the tables of a drawing whose words changed: which cells, what they hold now, and the heights of rows that have to be written.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Shape;

/// What a save writes into one table.
#[derive(Clone, Debug, Default)]
pub struct TableEdit {
    /// The cells whose words are written, in the table's order.
    pub cells: Vec<CellEdit>,
    /// The height of each row in inches, by the row's place in the table, for every row when the heights are written; empty when no height is. A table the file holds is given them in the file, and
    /// one that is written anew in the element written.
    pub rows: Vec<f64>,
    /// The width of each column that the save states, in inches, by the column's place in the table; `None` for a column left as it is, and empty when none is stated. A new width of a table states the
    /// widths of its columns that had none.
    pub columns: Vec<Option<f64>>,
    /// The table has every word, and the look of each, that it had when its file was opened: an undo took the last edit back. The pictures that the file had beside it show the table again.
    pub as_read: bool,
}

/// One cell of a table whose words a save writes.
#[derive(Clone, Debug)]
pub struct CellEdit {
    pub row: u32,
    pub column: u32,
    /// The rows and columns that the cell covers as it is drawn: a span that the file says and that does not fit its table is none.
    pub spans: (u32, u32),
    /// The cell as the file has it, when the drawing still holds it; `None` for a table the file does not hold.
    pub old: Option<Arc<Shape>>,
    /// The cell as it is now.
    pub new: Arc<Shape>,
    /// The words differ from those the file holds: a save into the file writes them. `false` for a cell that is only marked as changed, which a table written anew still needs.
    pub differs: bool,
}

/// The tables of a drawing that a save writes words into, by page `ID` and the `ID` of the table's object shape.
pub type TableEdits = HashMap<(u32, u32), TableEdit>;

impl TableEdit {
    /// Whether a save into a file has anything to write: a cell whose words differ, rows to give a height, or columns to give a width.
    pub fn writes_into_file(&self) -> bool {
        !self.rows.is_empty() || !self.columns.is_empty() || self.cells.iter().any(|cell| cell.differs)
    }

    /// Whether a save into a file gives the table there all the words, and their look, that it was opened with: an earlier save wrote others.
    pub(crate) fn puts_words_back(&self) -> bool {
        self.as_read && self.cells.iter().any(|cell| cell.differs)
    }
}
