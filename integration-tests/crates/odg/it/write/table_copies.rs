//! What a save writes into a table besides its rows and cells is counted before it is kept: a file can state a row style, a style's name or a namespace prefix of any size,
//! and as many rows or cells as a table has places each take a copy of it.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Shape, TextPart};
use diacraft_odg::table::edit::{CellEdit, TableEdit};
use diacraft_odg::{Limits, OriginalPackage, WriteError, WriteOptions, Written, write_with};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, part};

/// The words of a refusal of the copies of row styles.
const ROW_STYLES: &str = "bytes in the row styles that a save writes into tables";

/// The words of a refusal of the markup of words.
const WORDS: &str = "bytes of the words that a save writes, with their markup";

/// The most bytes of one part, which holds the part once and not many copies of what it holds.
const PART: u64 = 4 * 1024 * 1024;

/// A frame `T` of a table of `columns` columns and the rows `rows`.
pub(super) fn frame(columns: usize, rows: &str) -> String {
    format!(
        "<draw:frame draw:name=\"T\" svg:width=\"6cm\" svg:height=\"3cm\" svg:x=\"2cm\" svg:y=\"9cm\"><table:table><table:table-column table:number-columns-repeated=\"{columns}\"/>{rows}</table:table></draw:frame>"
    )
}

/// A row style `name` of `height` cm, with `inside` before its properties.
pub(super) fn row_style(name: &str, height: u32, inside: &str) -> String {
    format!(
        "<style:style style:name=\"{name}\" style:family=\"table-row\">{inside}<style:table-row-properties style:row-height=\"{height}cm\"/></style:style>"
    )
}

/// `rows` rows of one cell, each on the style `style`.
pub(super) fn rows_on(style: &str, rows: usize) -> String {
    format!("<table:table-row table:style-name=\"{style}\"><table:table-cell/></table:table-row>").repeat(rows)
}

/// Saves the drawing with `edit` told of the table shape `id` of the first page, under a cap of `part_bytes` for one part.
fn save(o: &Open, id: u32, edit: TableEdit, part_bytes: u64) -> Result<Written, WriteError> {
    let page = o.doc.pages.get(0).unwrap();
    let mut limits = Limits::default();
    limits.container.max_part_bytes = part_bytes;
    let options = WriteOptions { limits, tables: Arc::new(HashMap::from([((page.id, id), edit)])), ..WriteOptions::default() };
    write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &options)
}

fn table_id(o: &Open) -> u32 {
    let page = o.doc.pages.get(0).unwrap();
    page.shapes.iter().find(|shape| shape.name_u.as_deref() == Some("T")).unwrap().id
}

/// Saves the table with the heights of its rows in inches.
pub(super) fn save_heights(o: &Open, heights: Vec<f64>, part_bytes: u64) -> Result<Written, WriteError> {
    save(o, table_id(o), TableEdit { rows: heights, ..TableEdit::default() }, part_bytes)
}

/// The changed words `x` of the cells of row 0 from column 0 to `columns`.
fn typed(columns: u32) -> TableEdit {
    let cells = (0..columns).map(|column| {
        let mut new = Shape::new(2_000 + column);
        Arc::make_mut(new.text.get_or_insert_with(Default::default)).parts.push(TextPart::Chars("x".into()));
        CellEdit { row: 0, column, spans: (1, 1), old: None, new: Arc::new(new), differs: true }
    });
    TableEdit { cells: cells.collect(), ..TableEdit::default() }
}

#[track_caller]
fn refused(saved: Result<Written, WriteError>, of: &str) {
    let Err(WriteError::Limit { what, max }) = saved else { panic!("not refused as a limit: {:?}", saved.map(|saved| saved.bytes.len())) };
    assert_eq!((what, max), (of, PART));
}

#[test]
fn a_row_style_of_megabytes_is_not_copied_for_each_height_that_the_words_need() {
    let comment = format!("<!--{}-->", "c".repeat(3 * 1024 * 1024));
    let o = open(&Drawing::a4().auto(&row_style("big", 1, &comment)).page(&frame(1, &rows_on("big", 16))));

    // One height for every row: one new style, which holds the comment once.
    let saved = save_heights(&o, vec![1.0; 16], 4 * PART).unwrap();
    assert_eq!(part(&saved.bytes, "content.xml").matches("style:name=\"ro1\"").count(), 1);

    let heights = (0..16).map(|row| 1.0 + f64::from(row) * 0.1).collect();
    refused(save_heights(&o, heights, PART), ROW_STYLES);
}

#[test]
fn a_long_name_of_a_row_style_is_not_written_into_every_row_without_a_count() {
    let long = "n".repeat(512 * 1024);
    let styles = format!("{}{}", row_style("a", 1, ""), row_style(&long, 2, ""));
    let o = open(&Drawing::a4().auto(&styles).page(&frame(1, &rows_on("a", 16))));
    let (one, two) = (1.0 / 2.54, 2.0 / 2.54);

    // One row takes the height that the long style says, and names it.
    let mut heights = vec![one; 16];
    heights[0] = two;
    let saved = save_heights(&o, heights, PART).unwrap();
    assert_eq!(part(&saved.bytes, "content.xml").matches(&format!("table:style-name=\"{long}\"")).count(), 1);

    refused(save_heights(&o, vec![two; 16], PART), ROW_STYLES);
}

/// A table of one row of 16 empty cells in a drawing that binds a long prefix to the text namespace, under which the paragraphs of new words are written.
fn long_prefix() -> (Open, String) {
    let prefix = "a".repeat(256 * 1024);
    let mut drawing = Drawing::a4().page(&frame(16, &format!("<table:table-row>{}</table:table-row>", "<table:table-cell/>".repeat(16))));
    drawing.ns.push_str(&format!(" xmlns:{prefix}=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\""));
    (open(&drawing), prefix)
}

#[test]
fn the_paragraphs_written_into_empty_cells_are_counted() {
    let (o, prefix) = long_prefix();

    let saved = save(&o, table_id(&o), typed(1), PART).unwrap();
    assert_eq!(part(&saved.bytes, "content.xml").matches(&format!("<{prefix}:p>x</{prefix}:p>")).count(), 1);

    refused(save(&o, table_id(&o), typed(16), PART), WORDS);
}

#[test]
fn the_paragraphs_of_a_copied_table_are_counted() {
    let (mut o, _) = long_prefix();
    let page = Arc::make_mut(o.doc.pages.get_mut(0).unwrap());
    let mut copy = Shape::clone(page.shapes.iter().find(|shape| shape.name_u.as_deref() == Some("T")).unwrap());
    (copy.id, copy.name_u) = (1_000, Some("U".into()));
    page.shapes.push(Arc::new(copy));

    assert!(save(&o, 1_000, typed(1), PART).is_ok());

    refused(save(&o, 1_000, typed(16), PART), WORDS);
}
