//! **A table with a new size** is laid out as opening would lay out the file that a save writes for it. Its columns keep their proportions, and a width that would
//! leave one less than its least is made a little wider, one that leaves none so. Its rows are shared against the height it was given, and are higher than it in all only when their words need
//! more. They start from the rows that a save just before would have left in the file. Its top left corner stays, and its lines keep their distance to the edges they stood at.

use std::sync::Arc;

use diacraft_doc::{CellMark, Document, Shape, ShapeRef, TableMark};

use super::geometry::{self, Grid, number};
use super::lines::{self, Edges};
use super::opening::{hundredths, need_of_member, rows_for_size, rows_for_words};
use super::rows::{cells_of, member_mut, restamp, set_cell_mark};
use super::{Changed, columns};
use crate::draw::{Problem, page_index};

/// Lays out the table at `table`, which the edit of `change` gave a new size, and sets `mark` on it: its rows hold no height that words added, and each cell whose words changed takes the height
/// that its words need now, from which a later change of them is measured.
pub(super) fn lay(next: &mut Document, before: &Document, change: &Changed, table: &ShapeRef, mark: TableMark) -> Result<(), Problem> {
    let per_inch = crate::draw::units_per_inch(next, change.page);
    let snapshot = next.clone();
    let at = page_index::find_shape(before, change.page, change.table);
    let was = at.as_ref().and_then(|at| before.shape(at)).map(Arc::clone);
    let mut mark = match (&at, &was) {
        (Some(at), Some(was)) => starting(before, at, was, mark, crate::draw::units_per_inch(before, change.page)),
        _ => mark,
    };
    // A height that changes alone shares nothing anew among the columns that state no width.
    let wide = hundredths(number(&group_of(next, table)?, "Width") / per_inch);
    let across = was.as_ref().is_none_or(|was| hundredths(number(was, "Width") / crate::draw::units_per_inch(before, change.page)) != wide);
    lay_columns(next, table, &mut mark, (per_inch, across))?;
    let group = group_of(next, table)?;
    let members = cells_of(&group);
    let cells: Vec<(CellMark, Option<f64>)> = members.iter().map(|member| (member.mark, need_of_member(next, table, member))).collect();
    let grid = Grid::of(&group, &mark);
    let rows = rows_for_size(&mark.row_heights, &cells, number(&group, "Height") / per_inch);
    let heights: Vec<f64> = rows.iter().map(|height| height * per_inch).collect();
    let had = grid.heights();
    if heights.len() == had.len() && differ(&had, &heights, per_inch) {
        geometry::write(next, table, &grid, &heights)?;
    }
    if let Some(was) = was {
        let old = Edges::of(&was, &mark);
        let new = Edges::of(&group_of(next, table)?, &mark);
        lines::keep_distance(next, table, &was, &old, &new)?;
    }
    for (member, (_, need)) in members.iter().zip(&cells).filter(|(member, _)| member.mark.old_height.is_some()) {
        let cell = CellMark { old_height: Some(need.unwrap_or(0.0)), ..member.mark };
        set_cell_mark(member_mut(next, change.page, table, member.at)?, cell);
    }
    let mark = TableMark { row_growth: Vec::new(), ..mark };
    crate::draw::settle(next, &snapshot, change.page, &[change.table], &[])?;
    restamp(next, table, mark)
}

/// `mark` with the rows that a save just before the edit would have left in the file, which a new size starts from: the rows it states, or the rows as drawn where the save would write them, since
/// a row had grown by its words or opening would find others. `was` is the table's group at `at` of `before`.
fn starting(before: &Document, at: &ShapeRef, was: &Shape, mark: TableMark, per_inch: f64) -> TableMark {
    let drawn: Vec<f64> = Grid::of(was, &mark).heights().iter().map(|height| height / per_inch).collect();
    if drawn.len() != mark.row_heights.len() || (mark.row_growth.is_empty() && !opens_other(before, at, was, &mark, &drawn, per_inch)) {
        return mark;
    }
    TableMark { row_heights: drawn, ..mark }
}

/// Whether opening would find other rows than `drawn`, in inches of the page, from the rows that `mark` states and the table's height.
fn opens_other(before: &Document, at: &ShapeRef, was: &Shape, mark: &TableMark, drawn: &[f64], per_inch: f64) -> bool {
    let height = number(was, "Height") / per_inch;
    let stated: f64 = mark.row_heights.iter().sum();
    let scaled = |(drawn, stated_row): (&f64, &f64)| stated > 0.0 && (hundredths(*drawn) - hundredths(stated_row / stated * height)).abs() <= 1;
    let members = cells_of(was);
    // Rows that are the stated ones scaled, under the words the file has, are what opening finds: the words need no measure.
    if members.iter().all(|member| member.mark.old_height.is_none()) && drawn.iter().zip(&mark.row_heights).all(scaled) {
        return false;
    }
    let cells: Vec<(CellMark, Option<f64>)> = members.iter().map(|member| (member.mark, need_of_member(before, at, member))).collect();
    let found = rows_for_words(&mark.row_heights, &cells, height);
    found.iter().zip(drawn).any(|(found, drawn)| (hundredths(*found) - hundredths(*drawn)).abs() > 1)
}

/// The columns of the table at `table` for its new width, the table made wider first when the columns do not take that width.
fn lay_columns(next: &mut Document, table: &ShapeRef, mark: &mut TableMark, (per_inch, across): (f64, bool)) -> Result<(), Problem> {
    let group = group_of(next, table)?;
    let width = columns::fitting(&group, mark, per_inch, across);
    let widened = hundredths(width / per_inch) != hundredths(number(&group, "Width") / per_inch);
    if widened {
        columns::widen(next, table, width)?;
    }
    let group = group_of(next, table)?;
    let now = columns::edges(&group, mark);
    match columns::laid(&group, mark, per_inch) {
        Some(edges) if widened || differ(&now, &edges, per_inch) => columns::write(next, table, &edges),
        _ => Ok(()),
    }
}

/// The group of the table at `table`, as it stands.
fn group_of(doc: &Document, table: &ShapeRef) -> Result<Shape, Problem> {
    doc.shape(table).map(|group| Shape::clone(group)).ok_or_else(|| Problem::failed("the table is gone"))
}

/// Whether two lists of places, in drawing units, differ by a hundredth of a millimetre of paper or more anywhere.
fn differ(a: &[f64], b: &[f64], per_inch: f64) -> bool {
    a.len() != b.len() || a.iter().zip(b).any(|(a, b)| hundredths(a / per_inch) != hundredths(b / per_inch))
}
