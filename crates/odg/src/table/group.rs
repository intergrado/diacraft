//! The group that stands for a table in a drawing, made from its grid and the object shape of its frame.
//!
//! The group keeps the frame's `ID`, place, look, links, connection points, layer and `.odg` data, the kept table among it. Its members are a cell for each cell of the grid, in the order of the table, and
//! in front of them a shape for the lines of each pen. Members stand in shares of the group's `Width` and `Height`, so a resize of the group takes them with it.

mod cell;
mod frame;
mod lines;
mod outline;
mod shares;
mod ties;

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, MemberMark, Shape, ShapeList, ShapeType, TableMark, Value, looks_stamp, words_stamp};

use self::frame::Frame;
use self::shares::Shares;
use super::places::{Span, owners};
use super::{Grid, MAX_TABLE_CELLS};

/// The cells a group of a table takes beside the frame's: a click takes the group, and its own outline is not drawn.
pub(crate) const GROUP_CELLS: [&str; 2] = ["SelectMode", "DisplayMode"];

/// The group for `grid`, in the place of `object`, the object shape of its frame. The members take the `ID`s `first_member`, `first_member + 1`, ...: the cells in the order of the table, then a shape
/// for each pen that has lines.
///
/// `None` for a table that is not drawn from its cells: no column, row or cell, more cells than [`MAX_TABLE_CELLS`], a size that is no number of 0 or more, cells that leave the grid or share a place, a
/// frame without a size, or `ID`s that would pass 32 bits.
pub fn group(grid: &Grid, object: &Shape, first_member: u32) -> Option<Shape> {
    if !is_drawn(grid) {
        return None;
    }
    let shares = Shares::new(grid)?;
    let frame = Frame::of(object)?;
    let mut members: Vec<Arc<Shape>> = Vec::new();
    cell::cells(&mut members, grid, &shares, &frame, first_member)?;
    lines::lines(&mut members, grid, &shares, &frame, first_member)?;
    let open = &grid.columns.open;
    let mark = TableMark {
        row_growth: Vec::new(),
        open_columns: if open.iter().any(Option::is_some) { open.clone() } else { Vec::new() },
        open_rows: grid.rows.open.iter().any(Option::is_some),
        rows: u32::try_from(grid.rows.shown.len()).ok()?,
        columns: u32::try_from(grid.columns.shown.len()).ok()?,
        column_widths: grid.columns.stated.clone(),
        row_heights: grid.rows.stated.clone(),
        looks: looks_stamp(members.iter().map(|member| &**member)),
        words: words_stamp(members.iter().map(|member| &**member)),
    };
    Some(shape_of(object, members, &mark))
}

/// Whether the grid is one that can be drawn from its cells.
fn is_drawn(grid: &Grid) -> bool {
    let sizes = |tracks: &[f64]| !tracks.is_empty() && tracks.iter().all(|n| n.is_finite() && *n >= 0.0);
    let tracks = [&grid.columns, &grid.rows].into_iter().all(|t| sizes(&t.shown) && sizes(&t.stated) && t.shown.len() == t.stated.len());
    if !tracks || grid.cells.is_empty() || grid.cells.len() > MAX_TABLE_CELLS {
        return false;
    }
    let (Ok(rows), Ok(columns)) = (u32::try_from(grid.rows.shown.len()), u32::try_from(grid.columns.shown.len())) else { return false };
    let spans: Vec<Span> =
        grid.cells.iter().map(|c| Span { row: c.row, column: c.column, rows: c.rows_spanned, columns: c.columns_spanned }).collect();
    owners(&spans, rows, columns).is_some()
}

/// The group itself: the object's shape as a group, with the members, the mark and the two cells of [`GROUP_CELLS`].
fn shape_of(object: &Shape, members: Vec<Arc<Shape>>, mark: &TableMark) -> Shape {
    let mut group = object.clone();
    group.kind = ShapeType::Group;
    group.foreign = None;
    group.children = ShapeList::from_vec(members);
    let sheet = Arc::make_mut(&mut group.sheet);
    for name in GROUP_CELLS {
        if sheet.cell(name).is_none() {
            sheet.cells.insert(CellName::new(name), Cell::constant(Value::number9(0.0)));
        }
    }
    group.ext.make_mut().odf.held.extend(mark.held());
    group
}

/// Puts the mark of a member on it.
fn mark(member: &mut Shape, mark: MemberMark) {
    member.ext.make_mut().odf.held.push(mark.held());
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/table/group/tests.rs"]
mod tests;
