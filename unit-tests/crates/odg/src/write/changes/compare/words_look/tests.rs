use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Master, Row, Section, SharedVec, Style, Text, TextPart, Value};

use super::super::tests::{number, sheet};
use super::*;
use crate::ext::fingerprint::text_fp;
use crate::index::{PageShapes, PageSource};

const MASTER: u32 = 7;
const FACE: u32 = 4;

/// A `Character` section of one row, the `ix`th, that holds `cells`.
fn characters(ix: u32, cells: &[(&str, Cell)]) -> Arc<Section> {
    let mut section = Section::new("Character", None);
    let mut row = Row { ix: Some(ix), ..Row::default() };
    for (name, cell) in cells {
        row.cells.insert(CellName::new(name), cell.clone());
    }
    section.rows.push(Arc::new(row));
    Arc::new(section)
}

fn formula(text: &str, value: f64) -> Cell {
    Cell::with_formula(text, Value::from_number(value))
}

/// A group of the master that says `words` of its own, with the direct cells `cells`.
fn group(words: Option<&str>, cells: &[(&str, Cell)]) -> Shape {
    let mut group = Shape::new(1);
    group.master = Some(MASTER);
    group.sheet = Arc::new(sheet(cells));
    group.text = words.map(said);
    group
}

fn said(words: &str) -> Arc<Text> {
    Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() })
}

/// The group with what its master gives it: the words `words` on a row that holds `cells`.
fn figure(words: &str, cells: &[(&str, Cell)]) -> Shape {
    let mut figure = group(Some(words), &[]);
    Arc::make_mut(&mut figure.sheet).sections.push(characters(0, cells));
    figure
}

/// A drawing with a root style and a master whose words are of the size `size`, made anew as a file read again gives them.
fn drawing(size: f64) -> Document {
    let mut doc = Document::empty();
    doc.styles.push(Arc::new(Style::default()));
    let mut shape = Shape::new(1);
    Arc::make_mut(&mut shape.sheet).sections.push(characters(0, &[("Size", number(size))]));
    doc.masters.push(Arc::new(Master { id: MASTER, shapes: ShapeList::from_vec(vec![Arc::new(shape)]), ..Master::default() }));
    doc
}

/// The index of a page whose group 1 has a face, with DiaCraft's data of its words when those of the markup are given.
fn index(words: Option<&str>) -> PageShapes {
    let mut index = PageShapes::new(PageSource::Page(0));
    if let Some(words) = words {
        index.note_face_words(1, (text_fp(words), None));
    }
    index
}

/// Whether the words of the group stay for the drawing `doc`, on a page that holds `page`.
fn stay(doc: &Document, (was, now, figure): (&Shape, &Shape, Option<&Shape>), page: &[(&str, Cell)], index: &PageShapes) -> bool {
    let base = drawing(0.1);
    let (blank, mut paged) = (Page::new(1, "page"), Page::new(1, "page"));
    paged.sheet = Arc::new(sheet(page));
    WordsLook::new(doc, &base).kept(FACE, (was, now, figure), (&paged, &blank), &InFile::as_read(index), &mut 0).is_some()
}

#[test]
fn the_words_of_a_group_that_moved_stay_and_changed_words_do_not() {
    let (was, moved) = (group(Some("Plan"), &[("PinX", number(1.0))]), group(Some("Plan"), &[("PinX", number(2.0))]));
    let doc = drawing(0.1);
    assert!(stay(&doc, (&was, &moved, None), &[], &index(None)), "another program's words");
    assert!(stay(&doc, (&was, &moved, None), &[], &index(Some("Plan"))), "words with data");
    assert!(!stay(&doc, (&was, &moved, None), &[], &index(Some("Other"))), "the markup says other words");
    assert!(!stay(&doc, (&was, &group(Some("Plans"), &[]), None), &[], &index(None)), "changed words");
    let mut bold = moved.clone();
    Arc::make_mut(&mut bold.sheet).sections.push(characters(0, &[("Style", number(1.0))]));
    assert!(!stay(&doc, (&was, &bold, None), &[], &index(None)), "a changed row");
}

#[test]
fn a_changed_master_or_theme_writes_the_words_again() {
    let (was, moved) = (group(Some("Plan"), &[]), group(Some("Plan"), &[("PinX", number(2.0))]));
    assert!(!stay(&drawing(0.2), (&was, &moved, None), &[], &index(None)), "the master's size");
    let mut gone = drawing(0.1);
    gone.masters = SharedVec::from_vec(Vec::new());
    assert!(!stay(&gone, (&was, &moved, None), &[], &index(None)), "no master");
    let mut more = drawing(0.1);
    more.masters.push(Arc::new(Master { id: 9, ..Master::default() }));
    assert!(stay(&more, (&was, &moved, None), &[], &index(None)), "one more master gives this group nothing");
    assert!(!stay(&drawing(0.1), (&was, &moved, None), &[("ColorSchemeIndex", number(3.0))], &index(None)), "the page's theme");
    let other = Shape { master: Some(9), ..moved.clone() };
    assert!(!stay(&more, (&was, &other, None), &[], &index(None)), "another master");
}

#[test]
fn words_of_the_master_stay_only_when_the_file_is_known_to_say_them() {
    let (was, moved) = (group(None, &[]), group(None, &[("PinX", number(2.0))]));
    let shown = figure("Ann", &[("Size", number(0.1))]);
    let doc = drawing(0.1);
    assert!(stay(&doc, (&was, &moved, Some(&shown)), &[], &index(Some("Ann"))));
    assert!(!stay(&doc, (&was, &moved, Some(&shown)), &[], &index(Some("Bo"))), "the name the field shows changed");
    assert!(!stay(&doc, (&was, &moved, Some(&shown)), &[], &index(None)), "no data says what the file has");
}

#[test]
fn a_row_of_the_master_that_reads_a_cell_is_written_again_when_more_than_the_place_changed() {
    let sized = |size: &str, value| figure("Ann", &[("Size", formula(size, value))]);
    let (was, doc) = (group(None, &[("PinX", number(1.0)), ("Height", number(1.0))]), drawing(0.1));
    let moved = group(None, &[("PinX", number(2.0)), ("Height", number(1.0))]);
    let taller = group(None, &[("PinX", number(1.0)), ("Height", number(2.0))]);
    let index = index(Some("Ann"));
    assert!(stay(&doc, (&was, &moved, Some(&sized("Height*0.1", 0.1))), &[], &index), "a move does not reach the size");
    assert!(!stay(&doc, (&was, &taller, Some(&sized("Height*0.1", 0.2))), &[], &index), "a resize does");
    assert!(stay(&doc, (&was, &taller, Some(&sized("0.1*2", 0.2))), &[], &index), "a formula that reads no cell stands");
    assert!(!stay(&doc, (&was, &moved, Some(&sized("Sheet.5!Height*0.1", 0.1))), &[], &index), "another shape may have changed");
}
