//! A connection point that glue makes: it comes with the first end glued at its place and goes with the last (`docs/commands/connectors.md`, "Glue to the edge of a shape").
//!
//! The row holds `AutoGen` 1, the format's word for a point that was made automatically, so that a drawing that is saved and opened
//! still tells such a point from one that a person made. [`AutoPoint::come`] adds the row and [`leave`] takes it away, in the step of the edit that takes its last end off.

mod leaving;

pub(crate) use leaving::leave;

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, RowKey, SectionKey, SheetRef};

use super::local::ELEMENT;
use crate::draw::route::P;
use crate::draw::rows::{length, plain};
use crate::draw::{Problem, Reader, connector_glue, require_shape};

/// The cell that says who made a point: 1 for glue.
const MADE_BY: &str = "AutoGen";

/// A connection point that glue makes, in the frame of the shape it is made on.
#[derive(Clone, Debug)]
pub(crate) struct AutoPoint {
    /// Where the point stands: a formula with its value for a place that goes with the size of the shape, or a plain length.
    pub x: Cell,
    pub y: Cell,
    /// The way into the shape there (`DirX` and `DirY`), 0 and 0 for a point that faces no way.
    pub into: P,
}

impl AutoPoint {
    /// Glues an end at `at` on the page, in drawing units, to shape `shape`: to the connection point it has there already, whoever made it, else to this one, added after the others. → the
    /// number of the point's row, for [`EndGlue::Point`](crate::draw::EndGlue::Point). The caller writes the glue.
    pub(crate) fn come(self, doc: &mut Document, page: u32, shape: u32, at: P) -> Result<u32, Problem> {
        let name = free_name(doc, page, shape)?;
        connector_glue::point_or(doc, page, shape, at, |ix| Ok(self.row(ix, name)))
    }

    /// The row of number `ix`, or of the name `name` in a section whose rows have names.
    fn row(self, ix: u32, name: Option<Arc<str>>) -> Row {
        let mut row = Row { ix: name.is_none().then_some(ix), name, ..Row::default() };
        for (cell, value) in [("X", self.x), ("Y", self.y), ("DirX", length(self.into.0)), ("DirY", length(self.into.1)), (MADE_BY, plain(1.0))] {
            row.cells.insert(CellName::new(cell), value);
        }
        row
    }
}

/// The first free name `Row_<n>` for a new connection point of shape `shape`, when the ones it has go by names: `None` when they go by numbers.
fn free_name(doc: &Document, page: u32, shape: u32) -> Result<Option<Arc<str>>, Problem> {
    let sheet = SheetRef::Shape(require_shape(doc, page, shape)?);
    let rows = Reader::new(doc).resolver().effective_row_keys(&sheet, &SectionKey::new(ELEMENT, None)).unwrap_or_default();
    let used: HashSet<String> =
        rows.iter().filter_map(|row| if let RowKey::Name(name) = &row.key { Some(name.to_ascii_lowercase()) } else { None }).collect();
    if used.is_empty() {
        return Ok(None);
    }
    Ok((1_u64..).map(|n| format!("Row_{n}")).find(|name| !used.contains(&name.to_ascii_lowercase())).map(Arc::from))
}

/// Whether glue made the point of the row `row`.
fn is_made_by_glue(row: &Row) -> bool {
    row.cells.get(&CellName::new(MADE_BY)).and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number) == Some(1.0)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/conn_points/auto_point/tests.rs"]
mod tests;
