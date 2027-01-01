//! The widths that a save states for the columns of a table that state none in the file: after a new width, or in a table written anew whose columns opening would share
//! otherwise.

use diacraft_doc::{Page, TableMark};
use diacraft_odg::table::column_stated;

use super::found::Table;
use super::heights::{differ, page_factor, width};

/// The width of each column that the save states, in inches of the page, by the column's place; `None` for a column left as it is, and empty when none is stated. A share of nothing is stated as
/// 0.01 mm, since a file's width of 0 reads as none. `was` is the table as it was last read or saved, with the page's factor of then.
pub(super) fn widths(page: &Page, table: &Table<'_>, was: Option<(&Table<'_>, f64)>) -> Vec<Option<f64>> {
    let mark = &table.mark;
    if mark.open_columns.iter().all(Option::is_none) {
        return Vec::new();
    }
    let wide = width(table.group) * page_factor(page);
    let restated = match was {
        Some((was, factor)) => differ(&[width(was.group) * factor], &[wide]) || differ(&was.mark.column_widths, &mark.column_widths),
        None => differ(&shared(mark, wide), &mark.column_widths),
    };
    if !restated {
        return Vec::new();
    }
    mark.column_widths.iter().zip(&mark.open_columns).map(|(width, open)| open.is_some().then(|| width.max(inches(1)))).collect()
}

/// The widths that the columns of `mark` state when a file that gives the ones without none is opened `wide` inches wide.
fn shared(mark: &TableMark, wide: f64) -> Vec<f64> {
    let own: Vec<Option<i64>> =
        mark.column_widths.iter().zip(&mark.open_columns).map(|(width, open)| open.is_none().then(|| hundredths(*width))).collect();
    column_stated(&own, &mark.open_columns, Some(hundredths(wide))).into_iter().map(inches).collect()
}

#[expect(clippy::cast_possible_truncation, reason = "a table is far below 2^63 hundredths of a millimetre")]
fn hundredths(inches: f64) -> i64 {
    (inches * 2540.0).round() as i64
}

#[expect(clippy::cast_precision_loss, reason = "sizes are far below 2^52 hundredths")]
fn inches(hundredths: i64) -> f64 {
    hundredths as f64 / 2540.0
}
