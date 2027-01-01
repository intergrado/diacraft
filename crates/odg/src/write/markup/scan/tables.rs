//! The tables of the frames a save writes words into: where each column, row and cell lies, and which of the scan's kids are a cell's.

use diacraft_container::xml_scan::Tag;

use super::text_place::TextPlace;
use super::{Frame, Scanner, keep};
use crate::read::values::names::Ns;
use crate::write::WriteError;

const MEMORY_WORDS: &str = "memory for the tables of a part";

/// The table of one frame.
pub(crate) struct TableTag {
    pub page_at: usize,
    /// The frame's ordinal on its page.
    pub shape: u32,
    pub columns: Vec<ColumnTag>,
    pub rows: Vec<RowTag>,
}

/// One `table:table-column` element.
pub(crate) struct ColumnTag {
    pub open: (usize, usize),
    pub end: usize,
    /// What its start tag sees of the namespace declarations in force on it: the number of a snapshot of [`Scopes`](super::Scopes).
    pub scope: u32,
}

/// One `table:table-row` element.
pub(crate) struct RowTag {
    pub open: (usize, usize),
    pub close_start: usize,
    pub end: usize,
    pub cells: Vec<CellTag>,
}

/// One `table:table-cell` or `table:covered-table-cell` element.
pub(crate) struct CellTag {
    pub open: (usize, usize),
    pub close_start: usize,
    pub end: usize,
    pub lead: usize,
    pub scope: u32,
    /// Where the kids of the cell start and end in the scan's list.
    pub kids: (u32, u32),
}

/// The cell the scan is inside: how many elements are around it.
#[derive(Clone, Copy, Debug)]
pub(super) struct OpenCell {
    pub depth: usize,
}

/// Notes the row or the cell that `tag` opens, when it is one of a table the scan was asked for. A paragraph in a cell is one of the cell's.
pub(super) fn opened(sc: &mut Scanner<'_>, tag: &Tag<'_>, (ns, local): (Ns, &str), frame: &mut Frame) -> Result<(), WriteError> {
    let Some(((page_at, shape), _)) = sc.inside else { return Ok(()) };
    // A table inside a cell is no part of this one.
    if ns != Ns::Table || sc.open_cell.is_some() || !sc.ask.tables.contains(&(page_at, shape)) {
        return Ok(());
    }
    let cell = matches!(local, "table-cell" | "covered-table-cell");
    let column = local == "table-column";
    if !cell && !column && local != "table-row" {
        return Ok(());
    }
    let (lead, scope) = (sc.lead_of(tag), sc.take_scope()?);
    let kids = u32::try_from(sc.scan.kids.len()).unwrap_or(u32::MAX);
    let here = sc.scan.tables.last().is_some_and(|table| (table.page_at, table.shape) == (page_at, shape));
    if !here {
        keep(&mut sc.scan.tables, TableTag { page_at, shape, columns: Vec::new(), rows: Vec::new() }, MEMORY_WORDS)?;
    }
    let Some(table) = sc.scan.tables.last_mut() else { return Ok(()) };
    let open = (tag.start, tag.end);
    if column {
        return keep(&mut table.columns, ColumnTag { open, end: tag.end, scope }, MEMORY_WORDS);
    }
    if !cell {
        return keep(&mut table.rows, RowTag { open, close_start: tag.end, end: tag.end, cells: Vec::new() }, MEMORY_WORDS);
    }
    let Some(row) = table.rows.last_mut() else { return Ok(()) };
    keep(&mut row.cells, CellTag { open, close_start: tag.end, end: tag.end, lead, scope, kids: (kids, kids) }, MEMORY_WORDS)?;
    sc.open_cell = Some(OpenCell { depth: sc.stack.len() });
    frame.text = TextPlace::Own;
    Ok(())
}

/// Notes where the row or the cell that closes ends. As [`opened`] does, only for a frame the scan was asked for, whose table is the last one noted: the rows of another frame that the scan looks inside are
/// none of it.
pub(super) fn closed(sc: &mut Scanner<'_>, (ns, local): (Ns, &str), (close_start, end): (usize, usize)) {
    let Some(((page_at, shape), _)) = sc.inside else { return };
    if ns != Ns::Table || !sc.ask.tables.contains(&(page_at, shape)) {
        return;
    }
    let kids = u32::try_from(sc.scan.kids.len()).unwrap_or(u32::MAX);
    let depth = sc.stack.len();
    let Some(table) = sc.scan.tables.last_mut().filter(|table| (table.page_at, table.shape) == (page_at, shape)) else { return };
    if sc.open_cell.is_some_and(|open| open.depth == depth) {
        sc.open_cell = None;
        if let Some(cell) = table.rows.last_mut().and_then(|r| r.cells.last_mut()) {
            (cell.close_start, cell.end, cell.kids.1) = (close_start, end, kids);
        }
    } else if sc.open_cell.is_none()
        && local == "table-row"
        && let Some(row) = table.rows.last_mut()
    {
        (row.close_start, row.end) = (close_start, end);
    } else if sc.open_cell.is_none()
        && local == "table-column"
        && let Some(column) = table.columns.last_mut()
    {
        column.end = end;
    }
}
