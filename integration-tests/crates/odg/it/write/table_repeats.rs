//! A repeated row that a word goes into is cut into rows of its own, and what the copies take is counted before they are made: a file can state a row of any
//! size as many times as a table has places.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Shape, TextPart};
use diacraft_odg::table::edit::{CellEdit, TableEdit};
use diacraft_odg::{Limits, OriginalPackage, WriteError, WriteOptions, Written, write_with};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, part};

/// The words of the first cell, long enough that two copies of their row pass the cap of the test.
const WORDS: usize = 30_000;

/// A table of two columns whose one row element stands for three rows.
fn repeated() -> Open {
    let cell = |words: &str| format!("<table:table-cell><text:p>{words}</text:p></table:table-cell>");
    let row = format!("<table:table-row table:number-rows-repeated=\"3\">{}{}</table:table-row>", cell(&"w".repeat(WORDS)), cell("b"));
    let table = format!("<table:table><table:table-column table:number-columns-repeated=\"2\"/>{row}</table:table>");
    let frame = format!("<draw:frame draw:name=\"T\" svg:width=\"6cm\" svg:height=\"3cm\" svg:x=\"2cm\" svg:y=\"9cm\">{table}</draw:frame>");
    open(&Drawing::a4().page(&frame))
}

/// Saves the drawing with `new` written into the second cell of the second row, under a cap of `part_bytes` for one part.
fn save_a_word(o: &Open, part_bytes: u64) -> Result<Written, WriteError> {
    let page = o.doc.pages.get(0).unwrap();
    let table = page.shapes.iter().find(|shape| shape.name_u.as_deref() == Some("T")).unwrap();
    let mut new = Shape::new(1_000);
    Arc::make_mut(new.text.get_or_insert_with(Default::default)).parts.push(TextPart::Chars("new".into()));
    let cell = CellEdit { row: 1, column: 1, spans: (1, 1), old: None, new: Arc::new(new), differs: true };
    let edit = TableEdit { cells: vec![cell], ..TableEdit::default() };
    let mut limits = Limits::default();
    limits.container.max_part_bytes = part_bytes;
    let options = WriteOptions { limits, tables: Arc::new(HashMap::from([((page.id, table.id), edit)])), ..WriteOptions::default() };
    write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &options)
}

#[test]
fn the_copies_of_a_repeated_row_are_counted_before_they_are_made() {
    let o = repeated();

    let saved = save_a_word(&o, 200_000).unwrap();
    let content = part(&saved.bytes, "content.xml");
    assert_eq!(content.matches("<table:table-row").count(), 3, "a row of its own for the word, and one on each side");
    assert_eq!(content.matches("<text:p>new</text:p>").count(), 1);

    let refused = save_a_word(&o, 50_000);
    let Err(WriteError::Limit { what, max }) = refused else { panic!("not refused as a limit: {:?}", refused.map(|saved| saved.bytes.len())) };
    assert_eq!((what, max), ("bytes in the repeated rows and cells of the tables that are written into", 50_000));
}
