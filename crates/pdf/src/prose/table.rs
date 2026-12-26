//! The bands of a table: its header row and its rows, with the columns' widths.

use diacraft_report::{Cell, Run, Table};

use super::band::{Band, Column, Shade};
use super::breaks::{Extent, height};
use super::flow::{Setting, lay, reads_leftward};
use super::pieces::{PIECE_CHARS, Pieces};
use super::prose_error::ProseError;
use super::sheet::{Part, Tag};
use super::style::{LINE, Role, SHADE, inches, line, units};
use super::walk::Walk;

/// The room round the text of a cell, in inches.
const PADDING: f64 = 0.05;

/// The least width of a column in thousandths of a point, 0.6 inch, while there is room for it.
const LEAST_WIDTH: u32 = 43_200;

/// The room above a table, in thousandths of a point.
const ABOVE: u32 = 8_000;

/// The width of the lines of a table, in inches.
const LINE_WIDTH: f64 = 0.5 / 72.0;

/// The most characters of a row that are laid out at a time.
const ROW_CHARS: usize = 4 * PIECE_CHARS;

/// What the rows of one table have in common.
struct Grid<'t> {
    table: &'t Table,
    /// The index of the table among the report's blocks.
    block: usize,
    /// The sides of the columns, in inches from the left of the table: one more than there are columns.
    sides: Vec<f64>,
}

/// The bands of the table `table`, the block at `block`.
pub(super) fn bands(walk: &mut Walk<'_>, block: usize, table: &Table) -> Result<(), ProseError> {
    let grid = Grid { table, block, sides: sides(table, units(walk.width(false)).saturating_sub(1)) };
    let mut extent = Extent { before: ABOVE, around: units(2.0 * PADDING), line: line(Role::Body), whole: true, ..Extent::default() };
    let headed = !table.header.is_empty();
    if headed {
        let shown = row(walk, &grid, 0, &table.header, Extent { leads: true, ..extent })?;
        // A header row that takes most of a sheet is shown once.
        extent = Extent { before: 0, again: if shown <= walk.style.rooms().upright / 2 { shown } else { 0 }, ..extent };
    }
    for (at, cells) in table.rows.iter().enumerate() {
        row(walk, &grid, at.saturating_add(usize::from(headed)), cells, extent)?;
        extent.before = 0;
    }
    Ok(())
}

/// The bands of the row `at`: one, or more when a cell has text for many sheets, and none in a table without a column. Gives their height, in thousandths of a point.
fn row(walk: &mut Walk<'_>, grid: &Grid<'_>, at: usize, cells: &[Cell], extent: Extent) -> Result<u32, ProseError> {
    let columns = grid.table.columns.len();
    let most = (ROW_CHARS / columns.max(1)).clamp(1, PIECE_CHARS);
    let no_text: &[Run] = &[];
    let mut texts: Vec<Pieces<'_>> =
        (0..columns).map(|column| Pieces::new("", cells.get(column).map_or(no_text, |cell| cell.runs.as_slice()), most)).collect();
    let mut tall = 0u32;
    for nth in 0usize.. {
        let mut band = Band::new(Extent { before: if nth == 0 { extent.before } else { 0 }, ..extent });
        band.heads = extent.leads;
        for (column, text) in texts.iter_mut().enumerate() {
            let head = extent.leads || (column == 0 && grid.table.row_heads);
            let (left, right) = (side(grid, column), side(grid, column.saturating_add(1)));
            if head {
                band.behind.push(Shade { across: left..right, color: SHADE, outline: None });
            }
            let Some(spans) = text.next() else { continue };
            let role = if head { Role::Head } else { Role::Body };
            let align = grid.table.columns.get(column).map(|column| column.align).unwrap_or_default();
            let setting = Setting { role, align, leftward: reads_leftward(&spans) };
            let words = lay(walk.style, &spans, setting, Some(right - left - 2.0 * PADDING));
            band.extent.lines = band.extent.lines.max(words.lines());
            let part = if head { Part::Head { row: at, column } } else { Part::Cell { row: at, column } };
            band.columns.push(Column { x: left + PADDING, words, tag: Tag { block: grid.block, part } });
        }
        if band.columns.is_empty() {
            break;
        }
        band.behind.push(Shade { across: 0.0..side(grid, columns), color: LINE, outline: Some(LINE_WIDTH) });
        tall = tall.saturating_add(height(&band.extent, band.extent.lines));
        walk.emit(band)?;
    }
    Ok(tall)
}

/// The left side of the column `column`, or the right side of the table.
fn side(grid: &Grid<'_>, column: usize) -> f64 {
    grid.sides.get(column).copied().unwrap_or_default()
}

/// The sides of the columns of `table` when it is `room` thousandths of a point wide, in inches. A table of which a column has no share has columns of one width.
fn sides(table: &Table, room: u32) -> Vec<f64> {
    let mut shares: Vec<u16> = table.columns.iter().map(|column| column.share).collect();
    if shares.contains(&0) {
        shares.fill(1);
    }
    let mut at = 0u32;
    let mut sides = vec![0.0];
    for width in widths(&shares, room, LEAST_WIDTH) {
        at = at.saturating_add(width);
        sides.push(inches(at));
    }
    sides
}

/// The widths of columns with these `shares`, each above 0: together exactly `room`. No column is narrower than `least` while there is room for that; the others then share what is left.
fn widths(shares: &[u16], room: u32, least: u32) -> Vec<u32> {
    let columns = u32::try_from(shares.len()).unwrap_or(u32::MAX);
    let least = if columns.saturating_mul(least) <= room { least } else { 0 };
    let mut narrow = vec![false; shares.len()];
    loop {
        let (left, total) = remaining(shares, &narrow, room, least);
        let mut found = false;
        for (share, narrow) in shares.iter().zip(&mut narrow).filter(|(_, narrow)| !**narrow) {
            if u64::from(*share) * u64::from(left) < u64::from(least) * total {
                *narrow = true;
                found = true;
            }
        }
        if !found {
            break;
        }
    }
    let (left, total) = remaining(shares, &narrow, room, least);
    // Each side is worked out from the shares up to it, so that nothing is lost in rounding.
    let (mut shared, mut at) = (0u64, 0u32);
    let width = |(share, narrow): (&u16, &bool)| {
        if *narrow {
            return least;
        }
        shared += u64::from(*share);
        let side = u32::try_from((shared * u64::from(left)).checked_div(total).unwrap_or(0)).unwrap_or(left);
        let width = side.saturating_sub(at);
        at = side;
        width
    };
    shares.iter().zip(&narrow).map(width).collect()
}

/// The width that the columns that are not `narrow` share, and the sum of their shares.
fn remaining(shares: &[u16], narrow: &[bool], room: u32, least: u32) -> (u32, u64) {
    let mut left = room;
    let mut total = 0u64;
    for (share, narrow) in shares.iter().zip(narrow) {
        if *narrow {
            left = left.saturating_sub(least);
        } else {
            total += u64::from(*share);
        }
    }
    (left, total)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/prose/table/tests.rs"]
mod tests;
