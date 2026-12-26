//! Writes a table.

use super::inline;
use super::out::Out;
use crate::error::Error;
use crate::limits::MAX_COLUMNS;
use crate::table::{Align, Cell, Column, Table};

/// Which part of a table a row is in.
#[derive(Clone, Copy)]
enum Part {
    Header,
    Body { row_heads: bool },
}

/// Writes `table`; a table with no column is not written. Cells past the columns are not written, and missing ones are empty.
pub(super) fn write(out: &mut Out<'_>, table: &Table) -> Result<(), Error> {
    let columns = table.columns.get(..table.columns.len().min(MAX_COLUMNS)).unwrap_or_default();
    if columns.is_empty() {
        return Ok(());
    }
    out.push("<table>\n")?;
    widths(out, columns)?;
    if !table.header.is_empty() {
        out.push("<thead>\n")?;
        row(out, columns, &table.header, Part::Header)?;
        out.push("</thead>\n")?;
    }
    if !table.rows.is_empty() {
        out.push("<tbody>\n")?;
        for cells in &table.rows {
            row(out, columns, cells, Part::Body { row_heads: table.row_heads })?;
        }
        out.push("</tbody>\n")?;
    }
    out.push("</table>\n")
}

/// The widths of the columns as parts of the table's width, when every column has a share.
fn widths(out: &mut Out<'_>, columns: &[Column]) -> Result<(), Error> {
    if columns.iter().any(|column| column.share == 0) {
        return Ok(());
    }
    let total: u64 = columns.iter().map(|column| u64::from(column.share)).sum();
    out.push("<colgroup>")?;
    for column in columns {
        let tenths = u64::from(column.share) * 1_000 / total.max(1);
        let part = if tenths.is_multiple_of(10) { format!("{}", tenths / 10) } else { format!("{}.{}", tenths / 10, tenths % 10) };
        out.push(&format!("<col style=\"width:{part}%\">"))?;
    }
    out.push("</colgroup>\n")
}

fn row(out: &mut Out<'_>, columns: &[Column], cells: &[Cell], part: Part) -> Result<(), Error> {
    out.push("<tr>")?;
    for (at, column) in columns.iter().enumerate() {
        let (tag, scope) = match part {
            Part::Header => ("th", " scope=\"col\""),
            Part::Body { row_heads: true } if at == 0 => ("th", " scope=\"row\""),
            Part::Body { .. } => ("td", ""),
        };
        let align = match column.align {
            Align::Left => "",
            Align::Center => " style=\"text-align:center\"",
            Align::Right => " style=\"text-align:right\"",
        };
        out.push(&format!("<{tag}{scope}{align}>"))?;
        if let Some(cell) = cells.get(at) {
            inline::runs(out, &cell.runs, true)?;
        }
        out.push(&format!("</{tag}>"))?;
    }
    out.push("</tr>\n")
}
