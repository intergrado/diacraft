//! The rows of the tables of a drawing as it opens: each takes what its words need, and the table grows or shrinks from its top left corner, which stays. The rows of a table
//! that got a new size are laid by the same loop, but for what is left to share.

use std::collections::BTreeMap;

use diacraft_doc::{CellMark, Document, Shape, ShapeRef, TableMark};
use diacraft_odg::table::{RowCell, row_heights, row_heights_resized};

use super::geometry::{self, Grid};
use super::need;
use super::rows::{Member, cells_of, restamp};
use crate::draw::{Problem, page_index};

/// The hundredths of a millimetre in an inch.
const PER_INCH: f64 = 2540.0;

/// The height of each row that a table takes for its words: `stated` the rows as the file states them, `cells` each cell with what its words need, `frame` the height of the table. All in inches of
/// the page, laid out in whole hundredths of a millimetre.
pub(crate) fn rows_for_words(stated: &[f64], cells: &[(CellMark, Option<f64>)], frame: f64) -> Vec<f64> {
    let stated: Vec<i64> = stated.iter().copied().map(hundredths).collect();
    row_heights(&stated, &asked(cells), Some(hundredths(frame))).into_iter().map(inches).collect()
}

/// Each cell with the least height its words need, as the rows ask of it.
fn asked(cells: &[(CellMark, Option<f64>)]) -> Vec<RowCell> {
    cells.iter().map(|(mark, need)| RowCell { row: mark.row as usize, rows: mark.rows_spanned as usize, least: need.map_or(0, hundredths) }).collect()
}

/// [`rows_for_words`] for a table that got a new size: `frame` the height it was given, which the rows add up to unless their words need more.
pub(super) fn rows_for_size(stated: &[f64], cells: &[(CellMark, Option<f64>)], frame: f64) -> Vec<f64> {
    let stated: Vec<i64> = stated.iter().copied().map(hundredths).collect();
    row_heights_resized(&stated, &asked(cells), hundredths(frame)).into_iter().map(inches).collect()
}

/// Inches as whole hundredths of a millimetre.
#[expect(clippy::cast_possible_truncation, reason = "a table is far below 2^63 hundredths of a millimetre")]
pub(super) fn hundredths(inches: f64) -> i64 {
    (inches * PER_INCH).round() as i64
}

#[expect(clippy::cast_precision_loss, reason = "sizes are far below 2^52 hundredths")]
pub(super) fn inches(hundredths: i64) -> f64 {
    hundredths as f64 / PER_INCH
}

/// Lays the rows of the tables `tables`, each by the `ID`s of its page and its group, by what their words need. What reads a table follows it, and a group around one fits it.
pub(crate) fn lay_by_words(next: &mut Document, tables: &[(u32, u32)]) -> Result<(), Problem> {
    let before = next.clone();
    let mut laid: BTreeMap<u32, Vec<(u32, ShapeRef, TableMark)>> = BTreeMap::new();
    for &(page, table) in tables {
        if let Some((at, mark)) = lay_one(next, page, table)? {
            laid.entry(page).or_default().push((table, at, mark));
        }
    }
    if laid.is_empty() {
        return Ok(());
    }
    for (&page, tables) in &laid {
        let ids: Vec<u32> = tables.iter().map(|(id, ..)| *id).collect();
        crate::draw::settle(next, &before, page, &ids, &[])?;
    }
    crate::draw::refit_groups(&before, next)?;
    for (_, at, mark) in laid.into_values().flatten() {
        restamp(next, &at, mark)?;
    }
    Ok(())
}

/// The table `table` of page `page` with its rows laid by their words. → where it stands and its mark, when a row changed.
fn lay_one(next: &mut Document, page: u32, table: u32) -> Result<Option<(ShapeRef, TableMark)>, Problem> {
    let Some(at) = page_index::find_shape(next, page, table) else { return Ok(None) };
    let Some(group) = next.shape(&at).map(|group| Shape::clone(group)) else { return Ok(None) };
    let Some(mark) = group.ext.get().and_then(|data| TableMark::of(&data.odf)) else { return Ok(None) };
    let per_inch = crate::draw::units_per_inch(next, page);
    let cells: Vec<(CellMark, Option<f64>)> = cells_of(&group).iter().map(|member| (member.mark, need_of_member(next, &at, member))).collect();
    let grid = Grid::of(&group, &mark);
    let now = grid.heights();
    let laid = rows_for_words(&mark.row_heights, &cells, geometry::number(&group, "Height") / per_inch);
    let same = |(laid, now): (&f64, &f64)| hundredths(*laid) == hundredths(now / per_inch);
    if laid.len() != now.len() || laid.iter().zip(&now).all(same) {
        return Ok(None);
    }
    let heights: Vec<f64> = laid.iter().map(|height| height * per_inch).collect();
    geometry::write(next, &at, &grid, &heights)?;
    Ok(Some((at, mark)))
}

/// What the words of the cell `member` of the table at `table` need.
pub(super) fn need_of_member(doc: &Document, table: &ShapeRef, member: &Member) -> Option<f64> {
    let mut path = table.path.clone();
    path.push(u32::try_from(member.at).ok()?);
    need::of(doc, &ShapeRef { owner: table.owner, path }, member.width)
}
