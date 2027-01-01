//! Write a small, bounded `.xlsx` workbook of plain tables: the sheets, their headings and their cells, with no formula, in bytes the caller keeps.
//!
//! The package is the transitional form that the workbook reader (`workbook.rs`) reads, written in a fixed order with a fixed date, so that one book gives one
//! file. A text is an inline string and so never a formula, whatever it starts with. A book past a limit is refused with [`Error::Limit`] and no file.

mod cell;
mod names;
mod parts;
mod sheet;
mod styles;

use crate::{Error, MAX_COLUMNS, MAX_SHEETS};

/// The most rows of a sheet, the heading row included.
pub const MAX_BOOK_ROWS: usize = 1_048_576;

/// The most cells of all sheets together, the heading rows included.
pub const MAX_BOOK_CELLS: usize = 4_000_000;

/// The sheets of a workbook.
#[derive(Clone, Debug, PartialEq)]
pub struct Book {
    pub sheets: Vec<Sheet>,
}

/// One sheet: its name, its columns and its rows.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub name: String,
    /// The first row holds the headings, in bold, stays in view and has a filter. Without it the rows start at the first row of the sheet.
    pub heading_row: bool,
    pub columns: Vec<Column>,
    /// A row holds at most one value for each column; a shorter row is filled with empty cells.
    pub rows: Vec<Vec<Datum>>,
}

/// What a column of a sheet is: its heading, its width and how its numbers are shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    pub heading: String,
    pub width: Width,
    pub format: ColumnFormat,
}

/// How wide a column is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Width {
    /// This many characters, from 1 to 255.
    Characters(u16),
    /// The longest text of the heading and the first 200 rows, from 8 to 60 characters.
    FromTexts,
}

/// How a spreadsheet shows the numbers of a column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnFormat {
    General,
    Whole,
    /// At most 30 places.
    Decimal {
        places: u8,
    },
    /// The number is a share of one (0.5 shows as 50 %), with at most 30 places.
    Percent {
        places: u8,
    },
    Text,
}

/// What a cell holds.
#[derive(Clone, Debug, PartialEq)]
pub enum Datum {
    Empty,
    Text(String),
    /// A number that is not finite makes an empty cell.
    Number(f64),
}

/// A workbook that was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BookWritten {
    pub bytes: Vec<u8>,
    /// How many texts, headings included, were cut at [`MAX_FIELD_CHARS`](crate::MAX_FIELD_CHARS) characters.
    pub cut_texts: usize,
    /// How many sheets got another name than the one given.
    pub renamed_sheets: usize,
}

/// Writes `book` as a workbook of at most `cap` bytes. A book with no sheet and a row with more values than its sheet has columns are [`Error::Invalid`]; past
/// a limit of sheets, rows, columns, cells or bytes it is [`Error::Limit`], with no file.
///
/// Characters that XML does not allow are left out of the texts, a text is cut at [`MAX_FIELD_CHARS`](crate::MAX_FIELD_CHARS) characters as a spreadsheet
/// counts them (UTF-16 units), and a sheet's name that the format does not take is mended.
pub fn write_book(book: &Book, cap: usize) -> Result<BookWritten, Error> {
    within_limits(book)?;
    let (names, renamed_sheets) = names::mended(book.sheets.iter().map(|sheet| sheet.name.as_str()));
    let styles = styles::Styles::of(&book.sheets);
    let (bytes, cut_texts) = parts::package(&book.sheets, &names, &styles, cap)?;
    Ok(BookWritten { bytes, cut_texts, renamed_sheets })
}

/// The limits that are told from the book alone, before anything is written.
fn within_limits(book: &Book) -> Result<(), Error> {
    if book.sheets.is_empty() {
        return Err(Error::Invalid("a workbook needs a sheet"));
    }
    if book.sheets.len() > MAX_SHEETS {
        return Err(Error::Limit("sheets"));
    }
    let mut cells = 0_usize;
    for sheet in &book.sheets {
        if sheet.columns.len() > MAX_COLUMNS {
            return Err(Error::Limit("columns"));
        }
        let rows = sheet.rows.len().saturating_add(usize::from(sheet.heading_row));
        if rows > MAX_BOOK_ROWS {
            return Err(Error::Limit("rows"));
        }
        cells = cells.saturating_add(rows.saturating_mul(sheet.columns.len()));
        if cells > MAX_BOOK_CELLS {
            return Err(Error::Limit("cells"));
        }
        if sheet.rows.iter().any(|row| row.len() > sheet.columns.len()) {
            return Err(Error::Invalid("a row has more values than the sheet has columns"));
        }
    }
    Ok(())
}
