//! The sheets of a simulation's results as the bytes of a file: a workbook of every sheet, or one sheet as delimited text.

use diacraft_data::{Book, Column, ColumnFormat, Datum, Error, Separator, Sheet, Width, Writer, write_book};
use diacraft_sim::Cell;

use super::sheet::{Measure, SimulationSheet};
use crate::draw::Problem;

/// A file that was made of the results.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Made {
    pub(crate) bytes: Vec<u8>,
    /// The texts cut at the most a cell of a spreadsheet holds.
    pub(crate) cut_texts: usize,
    /// The texts that got a quote before them because a spreadsheet would run them as a formula. A workbook's text is never one.
    pub(crate) guarded_texts: usize,
}

/// A workbook with a sheet for each of `sheets`, of at most `cap` bytes: the headings stay in view and have a filter.
pub(crate) fn workbook(sheets: &[SimulationSheet], cap: usize) -> Result<Made, Problem> {
    let book = Book { sheets: sheets.iter().map(of_sheet).collect() };
    let written = write_book(&book, cap).map_err(|error| refused(&error, cap))?;
    Ok(Made { bytes: written.bytes, cut_texts: written.cut_texts, guarded_texts: 0 })
}

/// `sheet` as text with `separator` between its fields, of at most `cap` bytes.
pub(crate) fn delimited(sheet: &SimulationSheet, separator: Separator, cap: usize) -> Result<Made, Problem> {
    let failed = |error: Error| refused(&error, cap);
    let mut writer = Writer::new(separator, cap).map_err(failed)?;
    writer.record(&sheet.number_headings()).map_err(failed)?;
    for row in &sheet.rows {
        let fields: Vec<String> = row.iter().map(field).collect();
        writer.record(&fields).map_err(failed)?;
    }
    let written = writer.finish();
    Ok(Made { bytes: written.bytes, cut_texts: written.cut, guarded_texts: written.guarded })
}

fn of_sheet(sheet: &SimulationSheet) -> Sheet {
    let columns =
        sheet.columns.iter().map(|column| Column { heading: column.heading.clone(), width: Width::FromTexts, format: format_of(column.measure) });
    let rows = sheet.rows.iter().map(|row| row.iter().map(datum).collect());
    Sheet { name: sheet.name.words().to_owned(), heading_row: true, columns: columns.collect(), rows: rows.collect() }
}

/// How a spreadsheet shows a column: the value itself stays whole.
fn format_of(measure: Measure) -> ColumnFormat {
    match measure {
        Measure::Words | Measure::Time => ColumnFormat::General,
        Measure::Count => ColumnFormat::Whole,
        Measure::Money => ColumnFormat::Decimal { places: 2 },
        Measure::Share => ColumnFormat::Percent { places: 1 },
    }
}

#[expect(clippy::cast_precision_loss, reason = "a count of tokens or of units stays far below 2^53")]
fn datum(cell: &Cell) -> Datum {
    match cell {
        Cell::Text(text) => Datum::Text(text.clone()),
        Cell::Count(count) => Datum::Number(*count as f64),
        Cell::Time(number) | Cell::Money(number) | Cell::Share(number) => Datum::Number(*number),
        Cell::None => Datum::Empty,
    }
}

/// The text of a cell: the shortest digits that read back as its number, and nothing for a cell with nothing to tell.
fn field(cell: &Cell) -> String {
    match cell {
        Cell::Text(text) => text.clone(),
        Cell::Count(count) => count.to_string(),
        Cell::Time(number) | Cell::Money(number) | Cell::Share(number) if number.is_finite() => number.to_string(),
        Cell::Time(_) | Cell::Money(_) | Cell::Share(_) | Cell::None => String::new(),
    }
}

/// Why there is no file.
fn refused(error: &Error, cap: usize) -> Problem {
    match error {
        Error::Limit("file bytes" | "workbook bytes") => {
            Problem::failed(format!("the results take more than the file's limit of {cap} bytes, so no file was written"))
        }
        _ => Problem::failed(format!("the file could not be made: {error}. No file was written")),
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/simulation/export/tests.rs"]
mod tests;
