//! Writing a cell of a master being built. The names are the builder's own, so the model refuses none: a refusal is a fault of the table, which a test build stops at.

use std::collections::BTreeMap;
#[cfg(feature = "stencil-tables")]
use std::sync::Arc;

#[cfg(feature = "stencil-tables")]
use diacraft_doc::Shape;
use diacraft_doc::{Cell, CellAddr, CellName, Row, Sheet};

/// Puts a cell into a map of cells under `name`.
pub(in crate::stencil) fn put(cells: &mut BTreeMap<CellName, Cell>, name: &str, cell: Cell) {
    cells.insert(CellName::new(name), cell);
}

/// Puts a cell into a row under `name`.
pub(in crate::stencil) fn put_row_cell(row: &mut Row, name: &str, cell: Cell) {
    let written = row.put_cell(&CellName::new(name), cell);
    debug_assert!(written.is_ok(), "{written:?}");
}

/// Writes the cell of a sheet at `addr`.
pub(in crate::stencil) fn put_cell(sheet: &mut Sheet, addr: &CellAddr, cell: Cell) {
    let written = sheet.set_cell(addr, cell);
    debug_assert!(written.is_ok(), "{written:?}");
}

/// Writes the cell of a shape's own sheet at `addr`.
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) fn put_shape_cell(shape: &mut Shape, addr: &CellAddr, cell: Cell) {
    put_cell(Arc::make_mut(&mut shape.sheet), addr, cell);
}
