//! Why an edit of a table is refused, in the words a person reads.

/// Why an edit of a table is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    /// A cell was moved, deleted or taken out.
    CellMoved,
    /// A shape was put into a table.
    ShapeAdded,
    /// A cell's look or data changed.
    CellLook,
    /// The table's own fill or lines changed.
    OwnLook,
    /// The table was to take a behavior of its own.
    OwnBehavior,
    /// Words were put on the table itself.
    OwnWords(u32),
    /// A comment, glue or a layer was put on a cell of the table with this `ID`.
    OnCell(u32),
}

impl Refused {
    /// The words a person reads.
    pub fn words(self) -> String {
        match self {
            Refused::CellMoved => {
                crate::said!("A cell cannot be moved, deleted or taken out of its table. To empty it, delete its words.").to_owned()
            }
            Refused::ShapeAdded => crate::said!("Shapes cannot be added to a table. Group the table with them instead.").to_owned(),
            Refused::CellLook => {
                crate::said!("A cell of a table takes words and their looks only. Ungroup the table to change its fill, lines or size.").to_owned()
            }
            Refused::OwnLook => {
                crate::said!("A table of an OpenDocument drawing keeps its own fills and lines. Ungroup it to change them.").to_owned()
            }
            Refused::OwnBehavior => crate::said!("A table of an OpenDocument drawing keeps its own behavior. Ungroup it to change it.").to_owned(),
            Refused::OwnWords(id) => format!(crate::said!("This is a table. Name the cell: shape.members lists the cells of shape {id}."), id = id),
            Refused::OnCell(id) => format!(crate::said!("This is a cell of a table. Use the whole table, shape {id}, instead."), id = id),
        }
    }
}
