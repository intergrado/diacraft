//! One row of a path as a shape has it.

use diacraft_doc::Row;

/// One row of a path as a shape has it: the shape's own row, the row of the same number of its master, or both, of which the shape's says the more.
#[derive(Clone, Copy)]
pub(super) struct MergedRow<'a> {
    pub(super) near: Option<&'a Row>,
    pub(super) far: Option<&'a Row>,
}

impl<'a> MergedRow<'a> {
    fn rows(self) -> impl Iterator<Item = &'a Row> {
        [self.near, self.far].into_iter().flatten()
    }

    /// The type of the row: that of the nearest row that has one.
    pub(super) fn kind(self) -> Option<&'a str> {
        self.rows().find_map(|row| row.row_type.as_deref())
    }

    /// The number of the cell `name`: 0 for a cell that no row has, `None` for a value that is no number or for a cell that ends the search and holds no value, and the first cell that holds a value
    /// of a row nearer the shape: a cell with no value that does not end the search is passed over for the master's.
    pub(super) fn number(self, name: &str) -> Option<f64> {
        for cell in self.rows().filter_map(|row| row.cells.get(name)) {
            if let Some(value) = &cell.value {
                return value.number();
            }
            if cell.ends_search() {
                return None;
            }
        }
        Some(0.0)
    }
}
