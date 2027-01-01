//! A table of the report: its widths by the shares, its header row marked so that it repeats, its row heads bold, and its short rows kept whole.

use std::sync::Arc;

use craft_flow::{Cell as FlowCell, FBlock, FTable, Para};
use craft_wordmodel::table::MAX_ROWS;
use craft_wordmodel::{Align as WordAlign, Block, Document, Rgb};
use diacraft_report::{Align, Cell, Column, Table};

use crate::bookmarks::Bookmarks;
use crate::runs::{Look, inlines};

/// What lies behind a cell of the header row.
const SHADE: Rgb = Rgb(0xf1, 0xf1, 0xf1);

/// The most bytes of text of a cell, and the most line ends in it, for its row to be kept whole.
const SHORT_BYTES: usize = 300;
const SHORT_LINES: usize = 4;

/// The flow tables of `table`, with for each row whether it is short; none for a table with no column or no row. A table longer than a Word table takes is split, each part
/// with the header row.
pub(crate) fn tables(table: &Table, width: f32, bookmarks: &Bookmarks) -> Vec<(FTable, Vec<bool>)> {
    if table.columns.is_empty() || (table.header.is_empty() && table.rows.is_empty()) {
        return Vec::new();
    }
    let widths = widths(&table.columns, width);
    let heading = !table.header.is_empty();
    let per_part = MAX_ROWS.saturating_sub(usize::from(heading)).max(1);
    let parts: Vec<&[Vec<Cell>]> = if table.rows.is_empty() { vec![&[]] } else { table.rows.chunks(per_part).collect() };
    parts
        .into_iter()
        .map(|rows| {
            let mut flow_rows = Vec::new();
            let mut whole = Vec::new();
            if heading {
                flow_rows.push(header(table, bookmarks));
                whole.push(short(&table.header));
            }
            for row in rows {
                flow_rows.push(body_row(table, row, bookmarks));
                whole.push(short(row));
            }
            (FTable { rows: flow_rows, widths: widths.clone(), borderless: false, extra: None, kept: None, wrap: None }, whole)
        })
        .collect()
}

/// Keeps the short rows of each table of `document` from breaking across pages; `whole` has the rows of each table in the order of the body.
pub(crate) fn keep_whole(document: &mut Document, whole: &[Vec<bool>]) {
    let tables = document.body.iter_mut().filter(|block| matches!(block.as_ref(), Block::Table(_)));
    for (block, short_rows) in tables.zip(whole) {
        if let Block::Table(table) = Arc::make_mut(block) {
            for (row, short) in table.rows.iter_mut().zip(short_rows) {
                row.props.cant_split = *short;
            }
        }
    }
}

/// The widths of the columns by their shares of `width`, or equal ones when a column has no share. They are always given: without them the writer takes the width of the
/// last page, which may be a turned one.
fn widths(columns: &[Column], width: f32) -> Vec<f32> {
    let equal = columns.iter().any(|column| column.share == 0);
    let part = |column: &Column| if equal { 1.0 } else { f32::from(column.share) };
    let total: f32 = columns.iter().map(part).sum();
    // The writer takes no width of 1 point or less.
    columns.iter().map(|column| (width * part(column) / total).max(2.0)).collect()
}

fn header(table: &Table, bookmarks: &Bookmarks) -> Vec<FlowCell> {
    let look = Look { bold: true, size: None };
    table.header.iter().zip(&table.columns).map(|(cell, column)| flow_cell(cell, *column, look, true, bookmarks)).collect()
}

fn body_row(table: &Table, row: &[Cell], bookmarks: &Bookmarks) -> Vec<FlowCell> {
    row.iter()
        .zip(&table.columns)
        .enumerate()
        .map(|(at, (cell, column))| {
            let look = Look { bold: at == 0 && table.row_heads, size: None };
            flow_cell(cell, *column, look, false, bookmarks)
        })
        .collect()
}

fn flow_cell(cell: &Cell, column: Column, look: Look, header: bool, bookmarks: &Bookmarks) -> FlowCell {
    let align = match column.align {
        Align::Left => None,
        Align::Center => Some(WordAlign::Center),
        Align::Right => Some(WordAlign::Right),
    };
    let paragraph = Para { inlines: inlines(&cell.runs, look, bookmarks), align, ..Para::default() };
    FlowCell { blocks: vec![FBlock::Para(paragraph)], header, shading: header.then_some(SHADE), ..FlowCell::default() }
}

/// Whether the row of `cells` is short enough to be kept on one page.
fn short(cells: &[Cell]) -> bool {
    cells.iter().all(|cell| {
        let bytes: usize = cell.runs.iter().map(|run| run.text.len()).sum();
        let lines: usize = cell.runs.iter().map(|run| run.text.matches('\n').count()).sum();
        bytes <= SHORT_BYTES && lines <= SHORT_LINES
    })
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/docx/src/tables/tests.rs"]
mod tests;
