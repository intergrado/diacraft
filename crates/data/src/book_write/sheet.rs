//! The XML of one worksheet: its frozen heading, its column widths, its rows and its filter.

use super::cell::{self, Place};
use super::parts::{DECLARATION, MAIN};
use super::styles::{self, Styles};
use super::{Column, Datum, Sheet, Width};
use crate::Error;
use crate::range::letters;

/// The data rows a width that is told from the texts looks at.
const WIDTH_ROWS: usize = 200;

/// The least and the most characters of a width that is told from the texts.
const TEXT_WIDTHS: (usize, usize) = (8, 60);

/// The most characters of a width that is given.
const MAX_WIDTH: u16 = 255;

/// The worksheet part of `sheet`, of at most `room` bytes, and how many of its texts were cut.
pub(super) fn part(sheet: &Sheet, styles: &Styles, room: usize) -> Result<(Vec<u8>, usize), Error> {
    let columns: Vec<String> = (1..=sheet.columns.len()).map(letters).collect();
    let mut out = format!("{DECLARATION}<worksheet xmlns=\"{MAIN}\">").into_bytes();
    let frozen = filtered(sheet);
    if frozen.is_some() {
        out.extend_from_slice(
            b"<sheetViews><sheetView workbookViewId=\"0\"><pane ySplit=\"1\" topLeftCell=\"A2\" activePane=\"bottomLeft\" state=\"frozen\"/>\
              <selection pane=\"bottomLeft\" activeCell=\"A2\" sqref=\"A2\"/></sheetView></sheetViews>",
        );
    }
    widths(&mut out, sheet);
    let cut = rows(&mut out, sheet, styles, &columns, room)?;
    if let Some((column, row)) = frozen {
        out.extend_from_slice(format!("<autoFilter ref=\"A1:{column}{row}\"/>").as_bytes());
    }
    out.extend_from_slice(b"</worksheet>");
    within(&out, room)?;
    Ok((out, cut))
}

/// The last column's letters and the last row of the table with a heading row, which a filter covers; `None` for a sheet with no heading row or no column.
pub(super) fn filtered(sheet: &Sheet) -> Option<(String, usize)> {
    if !sheet.heading_row || sheet.columns.is_empty() {
        return None;
    }
    Some((letters(sheet.columns.len()), sheet.rows.len().saturating_add(1)))
}

fn widths(out: &mut Vec<u8>, sheet: &Sheet) {
    if sheet.columns.is_empty() {
        return;
    }
    out.extend_from_slice(b"<cols>");
    for (at, column) in sheet.columns.iter().enumerate() {
        let number = at + 1;
        let width = width(sheet, at, column);
        out.extend_from_slice(format!("<col min=\"{number}\" max=\"{number}\" width=\"{width}\" customWidth=\"1\"/>").as_bytes());
    }
    out.extend_from_slice(b"</cols>");
}

fn width(sheet: &Sheet, at: usize, column: &Column) -> usize {
    let characters = match column.width {
        Width::Characters(characters) => return usize::from(characters.clamp(1, MAX_WIDTH)),
        Width::FromTexts => {
            let heading = if sheet.heading_row { longest_line(&column.heading) } else { 0 };
            let values = sheet.rows.iter().take(WIDTH_ROWS).filter_map(|row| row.get(at));
            values.map(length).fold(heading, usize::max)
        }
    };
    characters.clamp(TEXT_WIDTHS.0, TEXT_WIDTHS.1)
}

/// The characters a value takes as it is shown in a cell, up to the widest a column gets.
fn length(value: &Datum) -> usize {
    match value {
        Datum::Empty => 0,
        Datum::Text(text) => longest_line(text),
        Datum::Number(number) => cell::digits(*number).map_or(0, |digits| digits.len()),
    }
}

fn longest_line(text: &str) -> usize {
    text.split('\n').map(|line| line.chars().take(TEXT_WIDTHS.1).count()).max().unwrap_or(0)
}

/// `<sheetData>`: the heading row and the rows, and how many of their texts were cut. A row with nothing to write is left out.
fn rows(out: &mut Vec<u8>, sheet: &Sheet, styles: &Styles, columns: &[String], room: usize) -> Result<usize, Error> {
    let mut cut = 0;
    out.extend_from_slice(b"<sheetData>");
    let mut number = 0_usize;
    if sheet.heading_row && !columns.is_empty() {
        number = 1;
        cut += heading(out, sheet, columns)?;
        within(out, room)?;
    }
    let attributes: Vec<String> =
        sheet.columns.iter().map(|column| styles.index(column.format).map_or_else(String::new, |s| format!(" s=\"{s}\""))).collect();
    for values in &sheet.rows {
        number += 1;
        if !values.iter().any(writes) {
            continue;
        }
        let row = number.to_string();
        out.extend_from_slice(format!("<row r=\"{row}\">").as_bytes());
        for ((value, column), style) in values.iter().zip(columns).zip(&attributes) {
            let place = Place { column, row: &row, style };
            match value {
                Datum::Empty => {}
                Datum::Text(text) => cut += usize::from(cell::write_text(out, &place, text)?),
                Datum::Number(value) => cell::write_number(out, &place, *value)?,
            }
            within(out, room)?;
        }
        out.extend_from_slice(b"</row>");
    }
    out.extend_from_slice(b"</sheetData>");
    Ok(cut)
}

fn heading(out: &mut Vec<u8>, sheet: &Sheet, columns: &[String]) -> Result<usize, Error> {
    let style = format!(" s=\"{}\"", styles::HEADING);
    let mut cut = 0;
    out.extend_from_slice(b"<row r=\"1\">");
    for (column, letters) in sheet.columns.iter().zip(columns) {
        let place = Place { column: letters, row: "1", style: &style };
        cut += usize::from(cell::write_text(out, &place, &column.heading)?);
    }
    out.extend_from_slice(b"</row>");
    Ok(cut)
}

/// Whether a value makes a cell.
fn writes(value: &Datum) -> bool {
    match value {
        Datum::Empty => false,
        Datum::Text(_) => true,
        Datum::Number(number) => number.is_finite(),
    }
}

fn within(out: &[u8], room: usize) -> Result<(), Error> {
    if out.len() > room { Err(Error::Limit("workbook bytes")) } else { Ok(()) }
}
