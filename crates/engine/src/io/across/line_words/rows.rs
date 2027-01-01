//! The `User` rows that say what a drawing held in the cells of a label's block that its file has others in.
//!
//! The `Value` of a row is the cell itself, its formula and its value. A value alone, in a row of a size, says that the connector took the size from its master, and is then the size that was
//! written; in the row of the turn it is the turn. A row with an empty value says that no sheet held the cell.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Lookup, RowKey, Section, SectionKey, Shape, Value};

/// The cells of a block that a save may write, beside the rows.
pub(super) const BLOCK: [&str; 5] = ["TxtWidth", "TxtHeight", "TxtLocPinX", "TxtLocPinY", "TxtAngle"];

/// A cell of the block that a file may have another one in than the drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Was {
    Width,
    Height,
    Turn,
}

impl Was {
    pub(super) const ALL: [Was; 3] = [Was::Width, Was::Height, Was::Turn];

    /// The name of the cell.
    pub(super) fn cell(self) -> &'static str {
        match self {
            Was::Width => "TxtWidth",
            Was::Height => "TxtHeight",
            Was::Turn => "TxtAngle",
        }
    }

    /// The name of the row.
    fn row(self) -> &'static str {
        match self {
            Was::Width => "DiaCraftWasTxtWidth",
            Was::Height => "DiaCraftWasTxtHeight",
            Was::Turn => "DiaCraftWasTxtAngle",
        }
    }

    /// The place of the row's `Value`.
    pub(super) fn addr(self) -> CellAddr {
        CellAddr::in_row("User", None, RowKey::name(self.row()), "Value")
    }

    /// What the row of `shape` itself says; a master's row says nothing of an instance.
    pub(super) fn of(self, shape: &Shape) -> Option<&Cell> {
        match shape.sheet.lookup(&self.addr()) {
            Lookup::Found(cell) => Some(cell),
            _ => None,
        }
    }
}

/// The cell of a row for a cell that no sheet held.
pub(super) fn nothing() -> Cell {
    Cell::constant(Value::from_text(""))
}

/// Whether a row says that no sheet held the cell.
pub(super) fn is_nothing(was: &Cell) -> bool {
    was.value.as_ref().is_none_or(|value| value.text().is_empty())
}

/// Whether the shape holds a row of these itself.
pub(super) fn has_one(shape: &Shape) -> bool {
    let is_one = |name: Option<&str>| name.is_some_and(|name| Was::ALL.iter().any(|was| was.row() == name));
    user(shape).is_some_and(|section| section.rows.iter().any(|row| is_one(row.name.as_deref())))
}

fn user(shape: &Shape) -> Option<&Arc<Section>> {
    shape.sheet.section(&SectionKey::new("User", None))
}

/// `shape` with the block and the rows that `filed`, the same connector of a file, has. `None` when its sheet has no place for them.
pub(super) fn as_filed(shape: &Shape, filed: &Shape) -> Option<Shape> {
    let mut own = shape.clone();
    let mut sheet = own.counted_sheet();
    for addr in BLOCK.map(CellAddr::direct) {
        match filed.sheet.lookup(&addr) {
            Lookup::Found(cell) => {
                sheet.set_cell(&addr, cell.clone()).ok()?;
            }
            _ => {
                sheet.remove_cell(&addr);
            }
        }
    }
    for was in Was::ALL {
        if let Some(cell) = was.of(filed) {
            sheet.set_cell(&was.addr(), cell.clone()).ok()?;
        }
    }
    Some(own)
}

/// Takes the rows off `shape`, and the section that held nothing else.
pub(super) fn take_off(shape: &mut Shape) {
    let key = SectionKey::new("User", None);
    let mut sheet = shape.counted_sheet();
    if let Ok(section) = sheet.section_mut(&key) {
        section.retain_rows(|row| !Was::ALL.iter().any(|was| row.name.as_deref() == Some(was.row())));
    }
    sheet.remove_sections(|section| {
        section.name.as_str() == "User"
            && section.ix.is_none()
            && section.rows.is_empty()
            && section.cells.is_empty()
            && !section.del
            && section.raw.is_empty()
            && section.passthrough.is_empty()
            && section.ext.is_empty()
    });
}
