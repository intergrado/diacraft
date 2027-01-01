//! The runs of an `.odg`'s text that a VSDX file gave a copy of the first row are on that row again.

use std::sync::Arc;

use diacraft_doc::whole_row::Unsaid;
use diacraft_doc::{
    Cell, CellName, Document, OdfParagraph, OdfRun, OdfTextStyle, Page, Row, RowKey, Section, SectionKey, Shape, ShapeList, Text, TextPart, Value,
    stamp_text_row,
};

use super::super::text_runs;
use super::on_first_rows_again;

/// A drawing of one shape whose words stand on the rows `marks` of letters: the first row bold, the second plain. Where `of_odg` says so, an `.odg` gave it the text.
fn drawing(marks: &[u32], of_odg: bool) -> Document {
    let mut section = Section::new("Character", None);
    let row = |ix: u32, style: &str| Row::indexed(ix, None, vec![("Style", Cell::constant(Value::from_text(style)))]);
    let first = row(0, "1");
    let mut text = Text { parts: marks.iter().flat_map(|ix| [TextPart::Cp(*ix), TextPart::Chars(Arc::from("a"))]).collect(), ..Text::default() };
    if of_odg {
        let style = OdfTextStyle { name: Some(Arc::from("P1")), stamp: Some(stamp_text_row(&first)), held: Vec::new() };
        text.ext.make_mut().odf.paragraphs = vec![OdfParagraph { style, ..OdfParagraph::default() }];
    }
    section.rows.extend([first, row(1, "0")]);
    let mut shape = Shape::new(1);
    Arc::make_mut(&mut shape.sheet).sections = vec![Arc::new(section)];
    shape.text = Some(Arc::new(text));
    let mut doc = Document::empty();
    doc.pages.push(Arc::new(Page { shapes: ShapeList::from_vec(vec![Arc::new(shape)]), ..Page::new(1, "P") }));
    doc
}

fn shape(doc: &Document) -> &Shape {
    doc.pages.get(0).and_then(|page| page.shapes.get(0)).expect("the shape")
}

fn edited(mut doc: Document, edit: impl FnOnce(&mut Shape)) -> Document {
    let page = Arc::make_mut(doc.pages.get_mut(0).expect("the page"));
    edit(Arc::make_mut(page.shapes.get_mut(0).expect("the shape")));
    doc
}

fn marks(doc: &Document) -> Vec<u32> {
    let parts = shape(doc).text.as_deref().map(|text| text.parts.as_slice()).unwrap_or_default();
    parts.iter().filter_map(|part| if let TextPart::Cp(ix) = part { Some(*ix) } else { None }).collect()
}

fn rows(doc: &Document) -> Vec<u32> {
    let section = shape(doc).sheet.section(&SectionKey::new("Character", None));
    section.into_iter().flat_map(|section| section.rows.iter()).filter_map(|row| row.ix).collect()
}

/// The marks of the words of `doc` once it is on its way back into an `.odg`.
fn marks_back(doc: &Document) -> Vec<u32> {
    marks(on_first_rows_again(doc).as_ref().unwrap_or(doc))
}

/// The cells of the row `ix` of letters that say how see-through they are.
fn see_through(doc: &Document, ix: u32) -> Option<&Cell> {
    let section = shape(doc).sheet.section(&SectionKey::new("Character", None))?;
    section.row(&RowKey::Ix(ix))?.cells.get("ColorTrans")
}

/// `doc` as a VSDX file holds it whose root style names `face`, or none for `0`.
fn numbered_under(face: &str, doc: &Document) -> Document {
    text_runs(doc, None, || Unsaid { face, language: "en-US" }).expect("the runs are given numbers")
}

fn numbered(doc: &Document) -> Document {
    numbered_under("Calibri", doc)
}

#[test]
fn the_words_that_stood_on_the_first_row_stand_on_it_again() {
    let there = numbered(&drawing(&[0, 1, 0, 1], true));
    assert_eq!((marks(&there), rows(&there)), (vec![0, 1, 2, 3], vec![0, 1, 2, 3]));
    let back = on_first_rows_again(&there).expect("the third run stands on a copy of the first row");
    assert_eq!((marks(&back), rows(&back)), (vec![0, 1, 0, 3], vec![0, 1, 3]));
    assert!(on_first_rows_again(&back).is_none(), "there is nothing left to join");
}

#[test]
fn the_words_of_a_file_whose_root_names_no_face_stand_on_the_first_row_again() {
    let there = numbered_under("0", &drawing(&[0, 1, 0], true));
    assert_eq!(marks(&on_first_rows_again(&there).expect("the third run stands on a copy of the first row")), [0, 1, 0]);
}

/// The words of a `text:span` that says by other words what the plain words of the paragraph say: its style stands on a row of its own.
#[test]
fn a_run_whose_style_stands_on_its_row_keeps_it() {
    let there = edited(numbered(&drawing(&[0, 1, 0], true)), |shape| {
        let row = shape.sheet.section(&SectionKey::new("Character", None)).and_then(|section| section.row(&RowKey::Ix(2))).expect("the third row");
        let style = OdfTextStyle { name: Some(Arc::from("T1")), stamp: Some(stamp_text_row(row)), held: Vec::new() };
        let text = Arc::make_mut(shape.text.as_mut().expect("the text"));
        text.ext.make_mut().odf.paragraphs[0].runs = vec![OdfRun { from: 2, to: 3, style, element: None }];
    });
    assert_eq!(marks_back(&there), [0, 1, 2]);
}

#[test]
fn words_that_were_given_another_format_keep_their_row() {
    let there = edited(numbered(&drawing(&[0, 1, 0], true)), |shape| {
        let section = Arc::make_mut(&mut Arc::make_mut(&mut shape.sheet).sections[0]);
        let row = section.rows.iter_mut().find(|row| row.ix == Some(2)).expect("the third row");
        Arc::make_mut(row).cells.insert(CellName::new("Style"), Cell::constant(Value::from_text("2")));
    });
    assert_eq!(marks_back(&there), [0, 1, 2]);
}

#[test]
fn a_copy_that_a_formula_names_keeps_its_number() {
    let there = edited(numbered(&drawing(&[0, 1, 0], true)), |shape| {
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Width"), Cell::with_formula("Char.Style[3]", None));
    });
    assert_eq!(marks_back(&there), [0, 1, 2]);
}

#[test]
fn a_text_that_no_odg_gave_is_left_as_it_is() {
    assert!(on_first_rows_again(&numbered(&drawing(&[0, 1, 0], false))).is_none());
}

/// A VSDX file states every cell of a row past the first. An `.odg` says that letters are not see-through by saying nothing, and the style that says the words still stands on the row.
#[test]
fn a_row_that_says_its_letters_are_not_see_through_says_it_no_more_and_its_style_stands() {
    let there = edited(numbered(&drawing(&[0, 1], true)), |shape| {
        let row = shape.sheet.section(&SectionKey::new("Character", None)).and_then(|section| section.row(&RowKey::Ix(1))).expect("the second row");
        let style = OdfTextStyle { name: Some(Arc::from("T1")), stamp: Some(stamp_text_row(row)), held: Vec::new() };
        let text = Arc::make_mut(shape.text.as_mut().expect("the text"));
        text.ext.make_mut().odf.paragraphs[0].runs = vec![OdfRun { from: 1, to: 2, style, element: None }];
    });
    assert!(see_through(&there, 1).is_some(), "the file states every cell");
    let back = on_first_rows_again(&there).expect("the second row says a cell less");
    assert_eq!((marks(&back), see_through(&back, 1)), (vec![0, 1], None));
    let section = shape(&back).sheet.section(&SectionKey::new("Character", None)).expect("the rows");
    let row = section.row(&RowKey::Ix(1)).expect("the second row");
    let text = shape(&back).text.as_ref().expect("the text");
    assert_eq!(text.ext.get().expect("what the file named").odf.paragraphs[0].runs[0].style.stamp, Some(stamp_text_row(row)));
}

#[test]
fn letters_that_are_see_through_stay_so() {
    let half = Cell::constant(Value::from_text("0.5"));
    let there = edited(numbered(&drawing(&[0, 1], true)), |shape| {
        let section = Arc::make_mut(&mut Arc::make_mut(&mut shape.sheet).sections[0]);
        let row = section.rows.iter_mut().find(|row| row.ix == Some(1)).expect("the second row");
        Arc::make_mut(row).cells.insert(CellName::new("ColorTrans"), half.clone());
    });
    let back = on_first_rows_again(&there);
    assert_eq!(see_through(back.as_ref().unwrap_or(&there), 1), Some(&half));
}
