//! The file the people of a chart are written to: text with commas in UTF-16 little-endian, or a workbook with one sheet.

use diacraft_data::{Book, Column, ColumnFormat, Datum, Error as DataError, Separator, Sheet, Width, Writer, write_book};

use super::form::Form;
use crate::org_import::HEADINGS;

/// The name of the workbook's one sheet.
const SHEET: &str = "Organization Data";

/// A file being made, record by record.
pub(super) enum Sink {
    Text(Writer),
    /// The rows are kept until the end, when the workbook is written; `spent` counts their texts against `cap`.
    Book {
        headings: Vec<String>,
        rows: Vec<Vec<Datum>>,
        spent: usize,
        cap: usize,
    },
}

/// A file that was made.
pub(super) struct Finished {
    pub bytes: Vec<u8>,
    /// The fields given a quote, so that a spreadsheet does not run them. A workbook's texts need none.
    pub guarded: usize,
    /// The fields cut at the most a cell holds.
    pub cut: usize,
}

impl Sink {
    /// A file of the form `form` with `headings`, of at most `cap` bytes.
    pub(super) fn new(form: Form, headings: &[String], cap: usize) -> Result<Self, DataError> {
        Ok(match form {
            Form::Csv => {
                // The reference's organization chart wizard refuses a UTF-8 file with a byte order mark, and writes UTF-16 itself.
                let mut writer = Writer::new_utf16(Separator::Comma, cap)?;
                writer.record(headings)?;
                Self::Text(writer)
            }
            Form::Xlsx => Self::Book { headings: headings.to_vec(), rows: Vec::new(), spent: 0, cap },
        })
    }

    /// One record; [`DataError::Limit`] of `file bytes` when the file has no room for it.
    pub(super) fn record(&mut self, fields: &[String]) -> Result<(), DataError> {
        match self {
            Self::Text(writer) => writer.record(fields),
            Self::Book { rows, spent, cap, .. } => {
                *spent = fields.iter().fold(*spent, |sum, field| sum.saturating_add(field.len()).saturating_add(1));
                if *spent > *cap {
                    return Err(DataError::Limit("file bytes"));
                }
                rows.push(fields.iter().zip(0..).map(|(field, at)| datum(field, at)).collect());
                Ok(())
            }
        }
    }

    pub(super) fn finish(self) -> Result<Finished, DataError> {
        match self {
            Self::Text(writer) => {
                let written = writer.finish();
                Ok(Finished { bytes: written.bytes, guarded: written.guarded, cut: written.cut })
            }
            Self::Book { headings, rows, cap, .. } => {
                let columns = headings.into_iter().enumerate().map(|(at, heading)| {
                    let format = if is_kind(at) { ColumnFormat::Whole } else { ColumnFormat::Text };
                    Column { heading, width: Width::FromTexts, format }
                });
                let sheet = Sheet { name: SHEET.to_owned(), heading_row: true, columns: columns.collect(), rows };
                let written = write_book(&Book { sheets: vec![sheet] }, cap)?;
                Ok(Finished { bytes: written.bytes, guarded: 0, cut: written.cut_texts })
            }
        }
    }
}

/// Whether the column at `at` is `Master_Shape`, the one column of numbers.
fn is_kind(at: usize) -> bool {
    HEADINGS.get(at) == Some(&"Master_Shape")
}

/// A cell of the workbook: every one a text but the kind of card.
fn datum(field: &str, at: usize) -> Datum {
    match field.parse::<f64>() {
        _ if field.is_empty() => Datum::Empty,
        Ok(number) if is_kind(at) => Datum::Number(number),
        _ => Datum::Text(field.to_owned()),
    }
}
