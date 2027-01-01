//! A repeated row or cell is split before a word or a height is written into one of the places it stands for: the part is made anew with the repeats cut, and the save
//! is made on it.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use super::repeats::{Passed, lacking};
use super::room::Room;
use super::tags::{attribute, cell_in, count, name_of, rows_of};
use crate::index::PageSource;
use crate::limits::Limits;
use crate::table::MAX_TABLE_CELLS;
use crate::table::edit::TableEdit;
use crate::write::markup::scan::{RowTag, TableTag};
use crate::write::{PageDiff, WriteError, WriteWork};

/// One replacement in the part: the bytes `from..to` become `text`.
struct Cut {
    from: usize,
    to: usize,
    text: Vec<u8>,
}

/// The places of one row that need an element of their own.
#[derive(Default)]
struct Own {
    /// The changed cells and what they cover.
    columns: BTreeSet<u32>,
    /// The last changed cell: a row that ends before it gets the cells it lacks.
    last: Option<u32>,
}

/// The part with each repeated row and cell that stands for a place to be written cut so that the place has its own element, and each row that ends before such a place filled up to it; `None` for a part that stays as it is. `tables` are the tables the
/// scan noted, `pages` the differences of the part's pages.
pub(in crate::write) fn split(
    bytes: &[u8],
    tables: &[TableTag],
    pages: &[&PageDiff],
    work: &mut WriteWork,
    limits: &Limits,
) -> Result<Option<Vec<u8>>, WriteError> {
    let mut room = Room::of(limits);
    let told = Arc::clone(&work.tables);
    let written = pages.iter().flat_map(|page| {
        let (PageSource::Page(at) | PageSource::MasterPage(at)) = page.source;
        page.tables.iter().map(move |table| ((at, table.ord), table.key))
    });
    let mut cuts: Vec<Cut> = Vec::new();
    for (at, key) in written {
        let (Some(table), Some(edit)) = (tables.iter().find(|table| (table.page_at, table.shape) == at), told.get(&key)) else { continue };
        work.charge_steps(table.rows.len())?;
        let rows = rows_of(bytes, &table.rows);
        let wanted = wanted(&rows, edit, work)?;
        for (first, repeated, row) in rows {
            if repeated as usize > MAX_TABLE_CELLS {
                return Err(WriteError::Mismatch("a table with more repeated rows than one that is drawn has"));
            }
            cut_row(bytes, (first, repeated, row), (edit, &wanted), &mut cuts, (&mut room, &mut *work, limits))?;
        }
    }
    if cuts.is_empty() {
        return Ok(None);
    }
    cuts.sort_by_key(|cut| cut.from);
    // The part made holds what the part held, counted here, and the cuts, counted as they were made. Both parts are held at once, so the save must have room for the new one.
    let size = cuts.iter().fold(bytes.len(), |size, cut| size.saturating_add(cut.text.len()));
    work.hold(size as u64, "memory for a part with the repeated rows and cells of its tables cut")?;
    work.charge_copy(bytes.len(), limits)?;
    let mut out = Vec::new();
    let mut done = 0;
    for cut in cuts {
        out.extend_from_slice(bytes.get(done..cut.from).unwrap_or_default());
        out.extend_from_slice(&cut.text);
        done = cut.to;
    }
    out.extend_from_slice(bytes.get(done..).unwrap_or_default());
    // The part it was made of goes.
    work.release(size as u64);
    Ok(Some(out))
}

/// The places, row by row, that need an element of their own.
fn wanted(rows: &[(u32, u32, &RowTag)], edit: &TableEdit, work: &mut WriteWork) -> Result<HashMap<u32, Own>, WriteError> {
    let grid = rows.last().map_or(0, |(first, repeated, _)| first.saturating_add(*repeated));
    let most = u32::try_from(MAX_TABLE_CELLS).unwrap_or(u32::MAX);
    let mut wanted: HashMap<u32, Own> = HashMap::new();
    for cell in edit.cells.iter().filter(|cell| cell.differs) {
        let (down, across) = (cell.spans.0.min(grid.saturating_sub(cell.row)), cell.spans.1.min(most));
        work.charge_steps((down as usize).saturating_mul(across as usize))?;
        for at in cell.row..cell.row.saturating_add(down) {
            wanted.entry(at).or_default().columns.extend((0..across).map(|right| cell.column.saturating_add(right)));
        }
        let own = wanted.entry(cell.row).or_default();
        own.last = own.last.max(Some(cell.column));
    }
    Ok(wanted)
}

/// The row element cut as its places need it.
fn cut_row(
    bytes: &[u8],
    (first, repeated, row): (u32, u32, &RowTag),
    (edit, wanted): (&TableEdit, &HashMap<u32, Own>),
    cuts: &mut Vec<Cut>,
    (room, work, limits): (&mut Room, &mut WriteWork, &Limits),
) -> Result<(), WriteError> {
    let empty = Own::default();
    let places: Vec<(u32, &Own)> = (first..first.saturating_add(repeated)).map(|at| (at, wanted.get(&at).unwrap_or(&empty))).collect();
    let height = |at: u32| edit.rows.get(at as usize).map(|h| h.to_bits());
    let heights_differ = !edit.rows.is_empty() && places.iter().any(|(at, _)| height(*at) != height(first));
    let needs_own = |own: &Own| !own.columns.is_empty() || heights_differ;
    if places.iter().all(|(_, own)| own.columns.is_empty()) && !heights_differ {
        return Ok(());
    }
    let whole = bytes.get(row.open.0..row.end).unwrap_or_default();
    let mut text = Vec::new();
    let mut passed = Passed::default();
    let mut emit = |count: u32, own: &Own, work: &mut WriteWork| -> Result<(), WriteError> {
        work.charge_steps(1 + whole.len() / 4096)?;
        let cells = cut_cells(bytes, row, own, (&mut *room, &mut *work, limits))?;
        room.take(cells.len(), work, limits)?;
        let element = repeated_as(&cells, row.open.1.saturating_sub(row.open.0), "number-rows-repeated", count);
        text.extend_from_slice(&element);
        Ok(())
    };
    for &(_, own) in &places {
        let Some(before) = passed.next(needs_own(own)) else { continue };
        if before > 0 {
            emit(before, &empty, work)?;
        }
        emit(1, own, work)?;
    }
    let after = passed.rest();
    if after > 0 {
        emit(after, &empty, work)?;
    }
    if text != whole {
        cuts.push(Cut { from: row.open.0, to: row.end, text });
    }
    Ok(())
}

/// The bytes of the row element with each repeated cell that stands for one of the places of `own` cut, and with the cells it lacks up to the last place that is written into.
fn cut_cells(bytes: &[u8], row: &RowTag, own: &Own, (room, work, limits): (&mut Room, &mut WriteWork, &Limits)) -> Result<Vec<u8>, WriteError> {
    let columns = &own.columns;
    let base = row.open.0;
    let mut out = Vec::new();
    let mut done = base;
    let mut first = 0_u32;
    for cell in &row.cells {
        let repeated = count(bytes, cell.open, "number-columns-repeated");
        let next = first.saturating_add(repeated);
        if repeated > 1 && repeated as usize <= MAX_TABLE_CELLS && columns.range(first..next).next().is_some() {
            out.extend_from_slice(bytes.get(done..cell.open.0).unwrap_or_default());
            let element = bytes.get(cell.open.0..cell.end).unwrap_or_default();
            let tag = cell.open.1.saturating_sub(cell.open.0);
            let mut passed = Passed::default();
            for column in first..next {
                let Some(before) = passed.next(columns.contains(&column)) else { continue };
                // The cell for this place, and the one for those passed.
                room.take(element.len().saturating_mul(2), work, limits)?;
                if before > 0 {
                    out.extend_from_slice(&repeated_as(element, tag, "number-columns-repeated", before));
                }
                out.extend_from_slice(&repeated_as(element, tag, "number-columns-repeated", 1));
            }
            let after = passed.rest();
            if after > 0 {
                room.take(element.len(), work, limits)?;
                out.extend_from_slice(&repeated_as(element, tag, "number-columns-repeated", after));
            }
            done = cell.end;
        }
        first = next;
    }
    let lacking = own.last.map_or(0, |last| lacking(first, last));
    if lacking > 0 {
        let name = name_of(bytes, row.open);
        let cell = format!("<{}/>", cell_in(name));
        room.take(cell.len().saturating_mul(lacking as usize), work, limits)?;
        let cells = cell.repeat(lacking as usize);
        // The cells go behind the last one of the row; a row that is one empty tag is opened for them.
        let (at, after, text) = match row.cells.last() {
            Some(last) => (last.end, last.end, cells),
            None if row.end == row.open.1 => (row.end.saturating_sub(2), row.end, format!(">{cells}</{name}>")),
            None => (row.close_start, row.close_start, cells),
        };
        out.extend_from_slice(bytes.get(done..at).unwrap_or_default());
        out.extend_from_slice(text.as_bytes());
        done = after;
    }
    out.extend_from_slice(bytes.get(done..row.end).unwrap_or_default());
    Ok(out)
}

/// The element `bytes`, whose start tag ends at `tag`, standing for `count` places: the attribute `local` says so, and is left out for one.
fn repeated_as(element: &[u8], tag: usize, local: &str, count: u32) -> Vec<u8> {
    let Some(attr) = attribute(element, (0, tag), local) else { return element.to_vec() };
    let (from, to, text) =
        if count == 1 { (attr.span.lead, attr.span.end, String::new()) } else { (attr.span.value.0, attr.span.value.1, count.to_string()) };
    let mut out = element.get(..from).unwrap_or_default().to_vec();
    out.extend_from_slice(text.as_bytes());
    out.extend_from_slice(element.get(to..).unwrap_or_default());
    out
}
