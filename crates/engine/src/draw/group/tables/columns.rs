//! Where the columns of a table stand, worked out from its cells, and the widths that opening would give them in a table of another width, written onto the cells; and the width a new size gives a table.

use std::sync::Arc;

use diacraft_doc::{Document, MemberMark, Shape, ShapeRef, TableMark};
use diacraft_odg::table::{CellWidth, column_stated, column_widths, frame_that_fits, least_width};

use super::geometry::{self, filled, number};
use super::opening::{hundredths, inches};
use crate::draw::{Problem, shape_mut};

/// The left edge of each column and the right edge of the last, from the left of the table's group `group`, as its cells stand, in drawing units. An edge that no cell begins or ends at is put between
/// its neighbours, by the widths of the file.
pub(super) fn edges(group: &Shape, mark: &TableMark) -> Vec<f64> {
    let columns = mark.column_widths.len();
    let mut edges: Vec<Option<f64>> = vec![None; columns.saturating_add(1)];
    for member in group.children.iter() {
        let Some(MemberMark::Cell(cell)) = member.ext.get().and_then(|data| MemberMark::of(&data.odf)) else { continue };
        let left = number(member, "PinX") - number(member, "LocPinX");
        let ends = [(cell.column, left), (cell.column.saturating_add(cell.columns_spanned), left + number(member, "Width"))];
        for (column, edge) in ends {
            if let Some(slot) = usize::try_from(column).ok().and_then(|column| edges.get_mut(column)) {
                *slot = Some(edge);
            }
        }
    }
    if let Some(first) = edges.first_mut() {
        *first = Some(0.0);
    }
    if let Some(last) = edges.last_mut() {
        *last = Some(number(group, "Width"));
    }
    filled(&edges, &mark.column_widths)
}

/// The width, in drawing units, that a new size gives the table `group`, which the edit left as wide as it is now: that width when no column gets less than its paddings and
/// 1 mm in it, and else one above it at which none does. `across` says that the width changed: then `mark` takes, for the columns that state none, their shares of the width asked for. A save
/// states these widths, so a table made wider for them shares none of it anew at opening.
pub(super) fn fitting(group: &Shape, mark: &mut TableMark, per_inch: f64, across: bool) -> f64 {
    let width = hundredths(number(group, "Width") / per_inch);
    if across && !mark.open_columns.is_empty() {
        mark.column_widths = in_frame(mark, width).into_iter().map(inches).collect();
    }
    let stated: Vec<i64> = mark.column_widths.iter().copied().map(hundredths).collect();
    inches(frame_that_fits(&stated, &asked(group), width)) * per_inch
}

/// What the columns of `mark` state in a frame `width` wide: their own width, and else a share of what those leave of it.
fn in_frame(mark: &TableMark, width: i64) -> Vec<i64> {
    let own: Vec<Option<i64>> =
        mark.column_widths.iter().zip(&mark.open_columns).map(|(wide, open)| open.is_none().then(|| hundredths(*wide))).collect();
    column_stated(&own, &mark.open_columns, Some(width))
}

/// The cells of the table `group` as its columns ask of them.
fn asked(group: &Shape) -> Vec<CellWidth> {
    group
        .children
        .iter()
        .filter_map(|member| {
            let MemberMark::Cell(cell) = MemberMark::of(&member.ext.get()?.odf)? else { return None };
            Some(CellWidth { column: cell.column as usize, columns: cell.columns_spanned as usize, least: least_of(member) })
        })
        .collect()
}

/// The least width of the cell `member`, in hundredths of a millimetre.
fn least_of(member: &Shape) -> i64 {
    let padding = |name: &str| hundredths(number(member, name));
    least_width(padding("LeftMargin"), padding("RightMargin"))
}

/// Makes the group of the table at `table` `width` wide, in drawing units, its top left corner where it was.
pub(super) fn widen(next: &mut Document, table: &ShapeRef, width: f64) -> Result<(), Problem> {
    let group = next.shape(table).ok_or_else(|| Problem::failed("the table is gone"))?;
    let cells = geometry::frame_wide(group, width);
    crate::draw::checked("width", width)?;
    geometry::write_frame(next, table, cells)
}

/// The edges that opening would give the columns of the table `group` at its width, `per_inch` drawing units to an inch of the page: the widths the file states, laid against that width,
/// each a share of it. `None` for a table whose columns have no width.
pub(super) fn laid(group: &Shape, mark: &TableMark, per_inch: f64) -> Option<Vec<f64>> {
    let width = number(group, "Width");
    let stated: Vec<i64> = mark.column_widths.iter().copied().map(hundredths).collect();
    let shown = column_widths(&stated, &asked(group), Some(hundredths(width / per_inch)));
    let total = shown.iter().fold(0_i64, |sum, wide| sum.saturating_add(*wide));
    if total <= 0 {
        return None;
    }
    let mut before = 0_i64;
    let mut edges = vec![0.0];
    for wide in shown {
        before = before.saturating_add(wide);
        edges.push(inches(before) / inches(total) * width);
    }
    Some(edges)
}

/// Puts the cells of the table at `table` between the column edges `edges`, as shares of the group's width.
pub(super) fn write(next: &mut Document, table: &ShapeRef, edges: &[f64]) -> Result<(), Problem> {
    let page = match table.owner {
        diacraft_doc::Owner::Page(page) => page,
        diacraft_doc::Owner::Master(_) => return Ok(()),
    };
    let group = shape_mut(next, page, &table.path).ok_or_else(|| Problem::failed("the table is gone"))?;
    let (id, width) = (group.id, number(group, "Width"));
    for at in 0..group.children.len() {
        let Some(member) = group.children.get_mut(at) else { continue };
        let Some(MemberMark::Cell(cell)) = member.ext.get().and_then(|data| MemberMark::of(&data.odf)) else { continue };
        let edge = |column: u32| usize::try_from(column).ok().and_then(|column| edges.get(column)).copied().unwrap_or(0.0);
        let (left, right) = (edge(cell.column), edge(cell.column.saturating_add(cell.columns_spanned)));
        let shares = [("PinX", left.midpoint(right)), ("Width", right - left)];
        geometry::tie(Arc::make_mut(member), id, "Width", width, shares, ("LocPinX", (right - left) / 2.0));
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/group/tables/columns/tests.rs"]
mod tests;
