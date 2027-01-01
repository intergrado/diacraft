//! The rows of a table whose words an edit changed: a row grows when the new words need more room than the old ones did and more than the row has, and shrinks no lower than the table had it. A
//! cell over several rows takes what it lacks from its last row. The top left corner of the table stays. A table that got a new size is laid out as a whole ([`super::resized`]).

use std::collections::BTreeSet;

use diacraft_doc::{CellMark, Document, MemberMark, Shape, ShapeRef, TableMark};

use super::geometry::{self, Grid};
use super::{Changed, marked_with, need, resized};
use crate::draw::page_index;
use crate::draw::{Problem, shape_mut};

/// A height that differs by no more than this is the same, in inches.
const SAME: f64 = 1e-9;

/// One cell of the table: its place among the members and what the mark says of it.
pub(super) struct Member {
    pub(super) at: usize,
    id: u32,
    pub(super) mark: CellMark,
    pub(super) width: f64,
}

/// Rows of the table of `change` grow and shrink for the words the edit left, and the cells, the lines, the frame and the marks follow. A table that needs no other row height keeps
/// its geometry. A table with a new size is laid out as opening would lay it.
pub(crate) fn reflow(next: &mut Document, before: &Document, change: &Changed) -> Result<(), Problem> {
    let Some(table) = page_index::find_shape(next, change.page, change.table) else { return Ok(()) };
    let Some(group) = next.shape(&table) else { return Ok(()) };
    let group = Shape::clone(group);
    let Some(mut mark) = group.ext.get().and_then(|data| TableMark::of(&data.odf)) else { return Ok(()) };
    let members = cells_of(&group);
    mark_changed(next, before, change, &table, &members)?;
    if change.resized {
        return resized::lay(next, before, change, &table, mark);
    }
    let members = cells_of(next.shape(&table).ok_or_else(|| Problem::failed("the table is gone"))?);
    let grid = Grid::of(&group, &mark);
    let heights = new_heights(next, &table, change, &members, &grid);
    let moved = heights.iter().zip(grid.heights()).any(|(new, old)| (new - old).abs() > SAME);
    let snapshot = next.clone();
    if moved {
        mark.row_growth = grid.growth_shares(&heights);
        geometry::write(next, &table, &grid, &heights)?;
        crate::draw::settle(next, &snapshot, change.page, &[change.table], &[])?;
    }
    restamp(next, &table, mark)
}

/// The cells of the table's group `group`, in the order they stand.
pub(super) fn cells_of(group: &Shape) -> Vec<Member> {
    let cell = |(at, member): (usize, &std::sync::Arc<Shape>)| {
        let Some(MemberMark::Cell(mark)) = member.ext.get().and_then(|data| MemberMark::of(&data.odf)) else { return None };
        Some(Member { at, id: member.id, mark, width: geometry::number(member, "Width") })
    };
    group.children.iter().enumerate().filter_map(cell).collect()
}

/// Each cell whose words the edit changed for the first time takes the height that its old words needed, in paper inches, and 0 where they cannot be measured.
fn mark_changed(next: &mut Document, before: &Document, change: &Changed, table: &ShapeRef, members: &[Member]) -> Result<(), Problem> {
    for member in members.iter().filter(|member| member.mark.old_height.is_none() && change.words.contains(&member.id)) {
        let old = page_index::find_shape(before, change.page, member.id);
        let old = old.and_then(|at| need::of(before, &at, geometry::number(before.shape(&at)?, "Width")));
        let mark = CellMark { old_height: Some(old.unwrap_or(0.0)), ..member.mark };
        set_cell_mark(member_mut(next, change.page, table, member.at)?, mark);
    }
    Ok(())
}

/// Puts `mark` on the cell `shape` in the place of the one it has.
pub(super) fn set_cell_mark(shape: &mut Shape, mark: CellMark) {
    let data = shape.ext.make_mut();
    data.odf.held.retain(|held| held.group != diacraft_doc::HeldGroup::Table);
    data.odf.held.push(MemberMark::Cell(mark).held());
}

/// The member of the table `table` at `at`, to change.
pub(super) fn member_mut<'a>(doc: &'a mut Document, page: u32, table: &ShapeRef, at: usize) -> Result<&'a mut Shape, Problem> {
    let mut path = table.path.clone();
    path.push(u32::try_from(at).map_err(|_| Problem::failed("the table has too many members"))?);
    shape_mut(doc, page, &path).ok_or_else(|| Problem::failed("the table is gone"))
}

/// The last row a cell stands in.
fn last_row(mark: &CellMark) -> u32 {
    mark.row.saturating_add(mark.rows_spanned.saturating_sub(1))
}

/// The rows to work out anew: those of the cells whose words changed, and the last row of a cell over several rows that one of them stands in.
fn rows_to_do(change: &Changed, members: &[Member]) -> BTreeSet<u32> {
    let changed = |member: &Member| change.words.contains(&member.id);
    let mut rows: BTreeSet<u32> = members.iter().filter(|member| changed(member)).map(|member| last_row(&member.mark)).collect();
    let mut spans: Vec<&CellMark> =
        members.iter().map(|member| &member.mark).filter(|mark| mark.rows_spanned > 1 && mark.old_height.is_some()).collect();
    // A span adds its own last row only, so one pass in the order of the last rows finds them all. The set is asked for the range: a file can state any number of rows.
    spans.sort_by_key(|mark| last_row(mark));
    for mark in spans {
        if rows.range(mark.row..=last_row(mark)).next().is_some() {
            rows.insert(last_row(mark));
        }
    }
    rows
}

/// The height of each row after the edit, in drawing units.
fn new_heights(doc: &Document, table: &ShapeRef, change: &Changed, members: &[Member], grid: &Grid) -> Vec<f64> {
    let rows = rows_to_do(change, members);
    let mut heights = grid.heights();
    let shown = grid.shown();
    let scale = crate::draw::units_per_inch(doc, change.page);
    // What a cell asks for above `base`: what its new words need more than the larger of `base` and what its old ones needed.
    let extra = |member: &Member, base: f64| -> f64 {
        let mut path = table.path.clone();
        let Ok(at) = u32::try_from(member.at) else { return 0.0 };
        path.push(at);
        let Some(new) = need::of(doc, &ShapeRef { owner: table.owner, path }, member.width) else { return 0.0 };
        let (new, old) = (new * scale, member.mark.old_height.unwrap_or(0.0) * scale);
        (new - base.max(old)).max(0.0)
    };
    // A row follows its words when the words of a cell that ends in it changed. Another row keeps its height, unless a cell that spans it lacks room.
    let worded: BTreeSet<u32> = members.iter().filter(|member| change.words.contains(&member.id)).map(|member| last_row(&member.mark)).collect();
    for &row in &rows {
        let Ok(at) = usize::try_from(row) else { continue };
        let Some(base) = shown.get(at).copied() else { continue };
        let most = members
            .iter()
            .filter(|member| member.mark.rows_spanned == 1 && member.mark.row == row && member.mark.old_height.is_some())
            .map(|member| extra(member, base))
            .fold(0.0, f64::max);
        if let Some(height) = heights.get_mut(at) {
            *height = if worded.contains(&row) { base + most } else { height.max(base + most) };
        }
    }
    let mut spans: Vec<&Member> = members.iter().filter(|member| member.mark.rows_spanned > 1 && member.mark.old_height.is_some()).collect();
    spans.sort_by_key(|member| member.mark.row.saturating_add(member.mark.rows_spanned));
    for member in spans {
        give_to_last_row(member, &rows, &shown, &mut heights, &extra);
    }
    heights
}

/// A cell over several rows gives its last row what its rows together lack of what it asks for.
fn give_to_last_row(member: &Member, rows: &BTreeSet<u32>, shown: &[f64], heights: &mut [f64], extra: &dyn Fn(&Member, f64) -> f64) {
    let last = last_row(&member.mark);
    if !rows.contains(&last) {
        return;
    }
    let (Ok(first), Ok(last)) = (usize::try_from(member.mark.row), usize::try_from(last)) else { return };
    let base: f64 = shown.iter().skip(first).take(last.saturating_sub(first).saturating_add(1)).sum();
    let now: f64 = heights.iter().skip(first).take(last.saturating_sub(first).saturating_add(1)).sum();
    let lack = (base + extra(member, base)) - now;
    if lack > SAME
        && let Some(height) = heights.get_mut(last)
    {
        *height += lack;
    }
}

/// The table's mark with the stamps of the members as they are now.
pub(super) fn restamp(doc: &mut Document, table: &ShapeRef, mark: TableMark) -> Result<(), Problem> {
    let page = match table.owner {
        diacraft_doc::Owner::Page(page) => page,
        diacraft_doc::Owner::Master(_) => return Ok(()),
    };
    let shape = shape_mut(doc, page, &table.path).ok_or_else(|| Problem::failed("the table is gone"))?;
    let members = || shape.children.iter().map(|member| &**member);
    let stamped = TableMark { looks: diacraft_doc::looks_stamp(members()), words: diacraft_doc::words_stamp(members()), ..mark };
    *shape = marked_with(shape, Some(&stamped));
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/group/tables/rows/tests.rs"]
mod tests;
