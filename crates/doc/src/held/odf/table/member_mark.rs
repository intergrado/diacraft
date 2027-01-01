//! What a member of a table's group is: a cell, or the lines of one look.

use crate::held::odf::{Held, HeldGroup, OdfShape};
use crate::sheet::raw::{Passthrough, RawAttrs};

/// The attribute that tells the mark of the lines of one look from a cell's.
const LINES: &str = "lines";

/// The place of a cell in its table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellMark {
    /// The row of the top left place, from 0.
    pub row: u32,
    /// The column of the top left place, from 0.
    pub column: u32,
    pub rows_spanned: u32,
    pub columns_spanned: u32,
    /// For a cell whose words were changed, the height in inches that the old words needed, or after a new size the height that its words needed at that size. `None` for a cell that is as the file has it.
    pub old_height: Option<f64>,
}

/// The mark of one member.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MemberMark {
    /// A cell of the table.
    Cell(CellMark),
    /// The lines of one look, a shape of its own in front of the cells.
    Lines,
}

impl MemberMark {
    /// The held value that says the mark.
    pub fn held(self) -> Held {
        let attrs = match self {
            MemberMark::Lines => RawAttrs::from_pairs([(LINES, "1")]),
            MemberMark::Cell(cell) => {
                let mut attrs = RawAttrs::from_pairs([
                    ("row", cell.row.to_string()),
                    ("column", cell.column.to_string()),
                    ("rows-spanned", cell.rows_spanned.to_string()),
                    ("columns-spanned", cell.columns_spanned.to_string()),
                ]);
                if let Some(height) = cell.old_height {
                    attrs.push("old-height", &height.to_string());
                }
                attrs
            }
        };
        Held { group: HeldGroup::Table, stamp: None, attrs, kept: Passthrough::new() }
    }

    /// The mark that `odf` holds, when it holds one of a member that reads.
    pub fn of(odf: &OdfShape) -> Option<MemberMark> {
        let held = odf.held.iter().find(|held| held.group == HeldGroup::Table)?;
        if held.attrs.get(LINES).is_some() {
            return Some(MemberMark::Lines);
        }
        let number = |name: &str| held.attrs.get(name)?.parse::<u32>().ok();
        let old_height = match held.attrs.get("old-height") {
            Some(text) => Some(text.parse::<f64>().ok().filter(|h| h.is_finite() && *h >= 0.0)?),
            None => None,
        };
        let cell = CellMark {
            row: number("row")?,
            column: number("column")?,
            rows_spanned: number("rows-spanned")?.max(1),
            columns_spanned: number("columns-spanned")?.max(1),
            old_height,
        };
        Some(MemberMark::Cell(cell))
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/doc/src/held/odf/table/member_mark/tests.rs"]
mod tests;
