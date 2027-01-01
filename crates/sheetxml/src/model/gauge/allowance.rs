//! What the writer of a `.vsdx` file may give a drawing beyond what its model holds ([`Allowance`]).

/// What the writer of a `.vsdx` file gives a drawing beyond what its model holds, at the most: XML items for each thing that it is given for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Allowance {
    /// For each shape.
    pub shape: u64,
    /// For each path, of a shape's own or of its master's.
    pub path: u64,
    /// For each shape with a picture or another foreign object.
    pub picture: u64,
    /// For each row of a layer.
    pub layer_row: u64,
    /// The cells that a whole row of letters or paragraphs states. A row of a wider drawing states as many as its widest.
    pub row_cells: u64,
    /// For each cell of such a row.
    pub cell: u64,
    /// For each such row beside its cells.
    pub row: u64,
    /// For each mark of a text.
    pub mark: u64,
    /// The bytes of an item that is given, at the most.
    pub item_bytes: u64,
}

impl Allowance {
    /// A row of letters, paragraphs or tabs that is made or made whole, where the widest row that it can be copied from has `widest` cells.
    pub(super) fn of_a_row(&self, widest: u64) -> u64 {
        self.row.saturating_add(self.cell.saturating_mul(self.row_cells.max(widest)))
    }

    /// What a text of `marks` marks may need: a mark and a row for each run, with a run more than the marks for the letters and for the paragraphs.
    pub(super) fn of_words(&self, marks: u64, widest: u64) -> u64 {
        marks.saturating_add(2).saturating_mul(self.of_a_row(widest).saturating_add(self.mark))
    }
}
