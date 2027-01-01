//! The places of a table's cells by name: the row and column of a cell, and the order the keyboard goes through them.

use std::collections::HashMap;

use diacraft_doc::{Document, MemberMark, Shape, ShapeRef, TableMark};

use crate::draw::page_index;

/// A cell of a table: the table it stands in, and its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableCell {
    /// The `ID` of the table's group.
    pub table: u32,
    /// The row of the top left place, from 1.
    pub row: u32,
    /// The column of the top left place, from 1.
    pub column: u32,
    pub rows_spanned: u32,
    pub columns_spanned: u32,
}

/// The place of the cell `id` of `page`; `None` for any other shape.
pub fn table_cell(doc: &Document, page: u32, id: u32) -> Option<TableCell> {
    let at = page_index::find_shape(doc, page, id)?;
    let (_, above) = at.path.split_last()?;
    let table = doc.shape(&ShapeRef { owner: at.owner, path: above.to_vec() })?;
    table.ext.get().and_then(|data| TableMark::of(&data.odf))?;
    place_in(table.id, doc.shape(&at)?)
}

/// The places of the cells of the table `table` of `page`, each under the `ID` of its cell; empty for a shape that is no table. The table is looked up once for all its cells, where [`table_cell`]
/// looks up the shape it is asked about: a list of many members takes this.
pub(crate) fn table_places(doc: &Document, page: u32, table: u32) -> HashMap<u32, TableCell> {
    let group = page_index::find_shape(doc, page, table).and_then(|at| doc.shape(&at));
    let Some(group) = group.filter(|group| group.ext.get().and_then(|data| TableMark::of(&data.odf)).is_some()) else { return HashMap::new() };
    group.children.iter().filter_map(|member| Some((member.id, place_in(group.id, member)?))).collect()
}

/// The place of `member` in the table `table`; `None` for the lines of the table.
fn place_in(table: u32, member: &Shape) -> Option<TableCell> {
    let Some(MemberMark::Cell(cell)) = member.ext.get().and_then(|data| MemberMark::of(&data.odf)) else { return None };
    Some(TableCell {
        table,
        row: cell.row.saturating_add(1),
        column: cell.column.saturating_add(1),
        rows_spanned: cell.rows_spanned,
        columns_spanned: cell.columns_spanned,
    })
}

/// Whether shape `id` of `page` is a table of an `.odg`.
pub fn is_table(doc: &Document, page: u32, id: u32) -> bool {
    let group = page_index::find_shape(doc, page, id).and_then(|at| doc.shape(&at));
    group.is_some_and(|group| group.ext.get().and_then(|data| TableMark::of(&data.odf)).is_some())
}

/// The `ID`s of the cells of the table `table` of `page`, in the order the Tab key goes through them: along each row, row by row, each cell once. Empty for a shape that is no table.
pub fn table_cells(doc: &Document, page: u32, table: u32) -> Vec<u32> {
    let group = page_index::find_shape(doc, page, table).and_then(|at| doc.shape(&at));
    let Some(group) = group.filter(|group| group.ext.get().and_then(|data| TableMark::of(&data.odf)).is_some()) else { return Vec::new() };
    let is_cell = |member: &&std::sync::Arc<diacraft_doc::Shape>| {
        matches!(member.ext.get().and_then(|data| MemberMark::of(&data.odf)), Some(MemberMark::Cell(_)))
    };
    group.children.iter().filter(is_cell).map(|member| member.id).collect()
}
