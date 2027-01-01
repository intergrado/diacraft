//! The markup of the words of shapes is counted by the text writer where it builds it: a file can bind a namespace prefix of any size, and every paragraph, list item, span, tab, space and break that a save
//! writes takes a copy of it.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Shape, TextPart};
use diacraft_odg::table::edit::{CellEdit, TableEdit};
use diacraft_odg::{Limits, OriginalPackage, WriteError, WriteOptions, Written, write_with};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, part, shape_mut};

/// The words of a refusal of the markup of words.
const WORDS: &str = "bytes of the words that a save writes, with their markup";

/// The most bytes of one part, which holds the part once and not many copies of what it holds.
const PART: u64 = 4 * 1024 * 1024;

/// A drawing of `shapes` that binds a long prefix to the text namespace, under which the markup of new words is written.
fn long_prefix(shapes: &str) -> (Open, String) {
    let prefix = "a".repeat(256 * 1024);
    let mut drawing = Drawing::a4().page(shapes);
    drawing.ns.push_str(&format!(" xmlns:{prefix}=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\""));
    (open(&drawing), prefix)
}

/// A rectangle named `name` with the paragraphs `inside`.
fn rect(name: &str, inside: &str) -> String {
    format!("<draw:rect draw:name=\"{name}\" svg:width=\"2cm\" svg:height=\"1cm\" svg:x=\"1cm\" svg:y=\"1cm\">{inside}</draw:rect>")
}

/// The id of the shape named `name` on the first page.
fn id_of(o: &Open, name: &str) -> u32 {
    let page = o.doc.pages.get(0).unwrap();
    page.shapes.iter().find(|shape| shape.name_u.as_deref() == Some(name)).unwrap().id
}

/// Gives the shape named `name` the words `words`.
fn say(o: &mut Open, name: &str, words: &str) {
    let id = id_of(o, name);
    let shape = shape_mut(&mut o.doc, 0, id);
    Arc::make_mut(shape.text.get_or_insert_with(Default::default)).parts = vec![TextPart::Chars(words.into())];
}

/// Saves the drawing under a cap of `part_bytes` for one part.
fn save(o: &Open, part_bytes: u64, tables: HashMap<(u32, u32), TableEdit>) -> Result<Written, WriteError> {
    let mut limits = Limits::default();
    limits.container.max_part_bytes = part_bytes;
    let options = WriteOptions { limits, tables: Arc::new(tables), ..WriteOptions::default() };
    write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &options)
}

#[track_caller]
fn refused(saved: Result<Written, WriteError>) {
    let Err(WriteError::Limit { what, max }) = saved else { panic!("not refused as a limit: {:?}", saved.map(|saved| saved.bytes.len())) };
    assert_eq!((what, max), (WORDS, PART));
}

/// How often `of` stands in the content of the saved file.
fn count(saved: &Written, of: &str) -> usize {
    part(&saved.bytes, "content.xml").matches(of).count()
}

#[test]
fn many_paragraphs_of_one_shape_are_counted() {
    let (mut o, prefix) = long_prefix(&rect("S", "<text:p>a</text:p>"));

    say(&mut o, "S", "a\nb");
    let saved = save(&o, PART, HashMap::new()).unwrap();
    assert_eq!(count(&saved, &format!("<{prefix}:p>b</{prefix}:p>")), 1);

    say(&mut o, "S", &["a"; 16].join("\n"));
    refused(save(&o, PART, HashMap::new()));
}

#[test]
fn the_words_of_many_shapes_are_counted() {
    let shapes: String = (0..16).map(|at| rect(&format!("S{at}"), "<text:p>a</text:p>")).collect();
    let (mut o, prefix) = long_prefix(&shapes);

    say(&mut o, "S0", "x\ty\tz");
    let saved = save(&o, PART, HashMap::new()).unwrap();
    assert_eq!(count(&saved, &format!("<{prefix}:tab")), 2);

    for at in 0..16 {
        say(&mut o, &format!("S{at}"), "x\ty\tz");
    }
    refused(save(&o, PART, HashMap::new()));
}

#[test]
fn the_first_paragraphs_of_many_shapes_are_counted() {
    let shapes: String = (0..16).map(|at| rect(&format!("S{at}"), "")).collect();
    let (mut o, prefix) = long_prefix(&shapes);

    say(&mut o, "S0", "new");
    let saved = save(&o, PART, HashMap::new()).unwrap();
    assert_eq!(count(&saved, &format!("<{prefix}:p>new</{prefix}:p>")), 1);

    for at in 0..16 {
        say(&mut o, &format!("S{at}"), "new");
    }
    refused(save(&o, PART, HashMap::new()));
}

#[test]
fn tabs_and_spaces_are_counted() {
    let (mut o, prefix) = long_prefix(&rect("S", "<text:p>a</text:p>"));

    say(&mut o, "S", "a\tb");
    let saved = save(&o, PART, HashMap::new()).unwrap();
    assert_eq!(count(&saved, &format!("<{prefix}:tab")), 1);

    say(&mut o, "S", &"a\t".repeat(32));
    refused(save(&o, PART, HashMap::new()));

    say(&mut o, "S", &"a  ".repeat(32));
    refused(save(&o, PART, HashMap::new()));
}

#[test]
fn the_items_of_a_list_are_counted() {
    let item = "<text:list-item><text:p>a</text:p></text:list-item>";
    let (mut o, _) = long_prefix(&rect("S", &format!("<text:list>{item}</text:list>")));

    say(&mut o, "S", "a\nb");
    assert!(save(&o, PART, HashMap::new()).is_ok());

    say(&mut o, "S", &["a"; 16].join("\n"));
    refused(save(&o, PART, HashMap::new()));
}

/// The changed words `x` of the cells of row 0 from column 0 to `columns`, each cell having had the word `a`.
fn typed(columns: u32) -> TableEdit {
    let cells = (0..columns).map(|column| {
        let word = |id, chars: &str| {
            let mut shape = Shape::new(id);
            Arc::make_mut(shape.text.get_or_insert_with(Default::default)).parts.push(TextPart::Chars(chars.into()));
            Arc::new(shape)
        };
        CellEdit { row: 0, column, spans: (1, 1), old: Some(word(3_000 + column, "a")), new: word(2_000 + column, "x\ty\tz"), differs: true }
    });
    TableEdit { cells: cells.collect(), ..TableEdit::default() }
}

#[test]
fn the_words_of_cells_that_had_a_paragraph_are_counted() {
    let cell = "<table:table-cell><text:p>a</text:p></table:table-cell>";
    let frame = format!(
        "<draw:frame draw:name=\"T\" svg:width=\"6cm\" svg:height=\"3cm\" svg:x=\"2cm\" svg:y=\"9cm\"><table:table><table:table-column table:number-columns-repeated=\"16\"/><table:table-row>{}</table:table-row></table:table></draw:frame>",
        cell.repeat(16)
    );
    let (o, _) = long_prefix(&frame);
    let page = o.doc.pages.get(0).unwrap().id;
    let table = id_of(&o, "T");

    assert!(save(&o, PART, HashMap::from([((page, table), typed(1))])).is_ok());

    refused(save(&o, PART, HashMap::from([((page, table), typed(16))])));
}
