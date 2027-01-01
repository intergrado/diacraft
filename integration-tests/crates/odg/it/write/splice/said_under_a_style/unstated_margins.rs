//! **Margins of words whose styles name none**: a read gives them LibreOffice's, so a save names a side where a read of the
//! element would give another margin than the session shows, and leaves out one that it gives back.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, Owner, Resolver, ShapeRef, SheetRef, Text, TextPart, Value};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, part, real, shape_mut};

const SIDES: [&str; 4] = ["TopMargin", "BottomMargin", "LeftMargin", "RightMargin"];
/// What LibreOffice gives a shape of a file with no common style, in the order of `SIDES`.
const UNSTATED: [f64; 4] = [0.125 / 2.54, 0.125 / 2.54, 0.25 / 2.54, 0.25 / 2.54];
/// What a new drawing of DiaCraft's own gives a shape.
const DIACRAFT: [f64; 4] = [4.0 / 72.0; 4];

/// A rectangle with words and an empty one beside it, in a file with no common style.
fn drawing() -> Open {
    let own = r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:fill="none"/></style:style>"#;
    let at = |x: u32| format!(r#"draw:style-name="gr1" svg:x="{x}cm" svg:y="2cm" svg:width="4cm" svg:height="6cm""#);
    let shapes = format!(r#"<draw:rect {}><text:p>Alpha beta</text:p></draw:rect><draw:rect {}><text:p/></draw:rect>"#, at(2), at(8));
    open(&Drawing::a4().auto(own).page(&shapes))
}

fn margins(doc: &Document, at: usize) -> [f64; 4] {
    let page = Owner::Page(doc.pages.get(0).unwrap().id);
    let path = SheetRef::Shape(ShapeRef { owner: page, path: vec![u32::try_from(at).unwrap()] });
    SIDES.map(|name| {
        let found = Resolver::new(doc).resolve(&path, &CellAddr::direct(name)).expect(name);
        found.value.cell.and_then(|cell| cell.value.as_ref()?.number()).expect(name)
    })
}

#[track_caller]
fn same(made: [f64; 4], expected: [f64; 4], what: &str) {
    for (made_side, expected_side) in made.iter().zip(expected) {
        assert!((made_side - expected_side).abs() < 1e-6, "{what}: {made:?} and not {expected:?}");
    }
}

fn id(file: &Open, at: usize) -> u32 {
    file.doc.pages.get(0).unwrap().shapes.get(at).unwrap().id
}

/// The file saved, and read again.
fn again(file: &Open) -> (Open, String) {
    let saved = real(&file.doc, &file.bytes, &file.index).unwrap_or_else(|e| panic!("{e}")).bytes;
    let content = part(&saved, "content.xml");
    (open_bytes(saved), content)
}

fn words(file: &mut Open, at: usize, words: &str) {
    let id = id(file, at);
    let text = (!words.is_empty()).then(|| Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }));
    shape_mut(&mut file.doc, 0, id).text = text;
}

#[test]
fn a_save_with_no_edit_of_words_without_margins_keeps_the_bytes() {
    let file = drawing();
    same(margins(&file.doc, 0), UNSTATED, "as read");
    let saved = real(&file.doc, &file.bytes, &file.index).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(saved.bytes, file.bytes);
}

#[test]
fn a_new_shape_without_margins_of_its_own_keeps_them_after_a_save() {
    let mut file = drawing();
    let mut shape = diacraft_doc::Shape::clone(file.doc.pages.get(0).unwrap().shapes.get(0).unwrap());
    shape.id = 100;
    shape.ext = Default::default();
    let sheet = Arc::make_mut(&mut shape.sheet);
    for name in SIDES {
        sheet.cells.remove(&CellName::new(name));
    }
    let x = Cell::constant(Value::from_text("6"));
    sheet.cells.insert(CellName::new("PinX"), x);
    Arc::make_mut(file.doc.pages.get_mut(0).unwrap()).shapes.push(Arc::new(shape));
    same(margins(&file.doc, 2), DIACRAFT, "as drawn");
    let (read, content) = again(&file);
    same(margins(&read.doc, 2), DIACRAFT, &content);
    let second = real(&read.doc, &read.bytes, &read.index).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(second.bytes, read.bytes, "a second save writes the same bytes");
}

#[test]
fn words_that_change_name_no_padding() {
    let mut file = drawing();
    words(&mut file, 0, "gamma");
    let (read, content) = again(&file);
    assert!(content.contains("gamma"), "{content}");
    assert!(!content.contains("fo:padding"), "{content}");
    same(margins(&read.doc, 0), UNSTATED, &content);
}

#[test]
fn words_typed_into_a_shape_that_had_none_keep_their_margins_after_a_save() {
    let mut file = drawing();
    words(&mut file, 1, "gamma");
    let session = margins(&file.doc, 1);
    same(session, DIACRAFT, "as typed");
    let (read, content) = again(&file);
    same(margins(&read.doc, 1), session, &content);
}

#[test]
fn words_taken_out_keep_the_margins_after_a_save() {
    let mut file = drawing();
    words(&mut file, 0, "");
    let (read, content) = again(&file);
    same(margins(&read.doc, 0), UNSTATED, &content);
}

/// A polygon with words, of a style with `properties`, and a formula put into its outline: DiaCraft's data then carries it as a section, and a read gives a
/// shape with one no margins of its own.
fn outline_with_a_formula(properties: &str) -> (Open, String) {
    let own =
        format!(r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:fill="none" {properties}/></style:style>"#);
    let polygon = r#"<draw:polygon draw:style-name="gr1" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="6cm" svg:viewBox="0 0 4000 6000" draw:points="0,0 4000,0 4000,6000 0,6000"><text:p>Alpha beta</text:p></draw:polygon>"#;
    let mut file = open(&Drawing::a4().auto(&own).page(polygon));
    let id = id(&file, 0);
    let sheet = Arc::make_mut(&mut shape_mut(&mut file.doc, 0, id).sheet);
    let geometry = sheet.sections.iter_mut().find(|section| section.name.as_str() == "Geometry").unwrap();
    let row = Arc::make_mut(&mut Arc::make_mut(geometry).rows[1]);
    row.cells.insert(CellName::new("X"), Cell::with_formula("1*1", Some(Value::from_text("1"))));
    let (read, content) = again(&file);
    assert!(content.contains("diacraft:s-Geometry-0="), "the data is there: {content}");
    (read, content)
}

#[test]
fn a_save_that_makes_a_shape_one_that_diacraft_drew_names_the_margins_it_reads_with() {
    let (read, content) = outline_with_a_formula("");
    assert!(content.contains(r#"fo:padding-left="0.25cm""#), "{content}");
    same(margins(&read.doc, 0), UNSTATED, &content);
}

#[test]
fn a_side_that_the_style_names_stays_on_a_shape_that_a_save_makes_one_that_diacraft_drew() {
    let (read, content) = outline_with_a_formula(r#"fo:padding-left="0.1cm""#);
    same(margins(&read.doc, 0), [UNSTATED[0], UNSTATED[1], 0.1 / 2.54, UNSTATED[3]], &content);
}

#[test]
fn a_save_that_puts_other_data_on_a_shape_names_no_padding() {
    let mut file = drawing();
    let id = id(&file, 0);
    let note = Cell::constant(Value::from_text("note"));
    Arc::make_mut(&mut shape_mut(&mut file.doc, 0, id).sheet).cells.insert(CellName::new("Comment"), note);
    let (read, content) = again(&file);
    assert!(content.contains("diacraft:cells="), "the data is there: {content}");
    assert!(!content.contains("fo:padding"), "{content}");
    same(margins(&read.doc, 0), UNSTATED, &content);
}

#[test]
fn a_margin_that_a_person_sets_is_written_alone() {
    let mut file = drawing();
    let id = id(&file, 0);
    let half = Cell::constant(Value::from_text(&(0.5_f64 / 2.54).to_string()));
    Arc::make_mut(&mut shape_mut(&mut file.doc, 0, id).sheet).cells.insert(CellName::new("LeftMargin"), half);
    let (read, content) = again(&file);
    assert!(content.contains(r#"fo:padding-left="0.5cm""#), "{content}");
    for side in ["fo:padding=", "fo:padding-top", "fo:padding-bottom", "fo:padding-right"] {
        assert!(!content.contains(side), "{side}: {content}");
    }
    same(margins(&read.doc, 0), [UNSTATED[0], UNSTATED[1], 0.5 / 2.54, UNSTATED[3]], &content);
}

/// The shape that `markup` says, of a style that names no padding, and a copy of it beside it, saved and read again.
fn copied(markup: &str) -> (Open, String) {
    let own = r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:fill="none"/></style:style>"#;
    let mut file = open(&Drawing::a4().auto(own).page(markup));
    let mut shape = diacraft_doc::Shape::clone(file.doc.pages.get(0).unwrap().shapes.get(0).unwrap());
    shape.id = 100;
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("PinX"), Cell::constant(Value::from_text("6")));
    Arc::make_mut(file.doc.pages.get_mut(0).unwrap()).shapes.push(Arc::new(shape));
    again(&file)
}

#[test]
fn a_copy_of_a_text_box_with_the_margins_of_a_read_keeps_them_after_a_save() {
    let (read, content) = copied(
        r#"<draw:frame draw:style-name="gr1" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="6cm"><draw:text-box><text:p>Alpha beta</text:p></draw:text-box></draw:frame>"#,
    );
    // (The copy is written as a custom shape with its outline as DiaCraft's data, and a read gives such a shape no margins of its own.)
    assert!(content.contains(r#"fo:padding-left="0.25cm""#), "{content}");
    same(margins(&read.doc, 0), UNSTATED, &content);
    same(margins(&read.doc, 1), UNSTATED, &content);
}

#[test]
fn a_copy_of_a_custom_shape_with_the_margins_of_a_read_names_no_padding() {
    let (read, content) = copied(
        r#"<draw:custom-shape draw:style-name="gr1" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="6cm"><text:p>Alpha beta</text:p><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#,
    );
    assert!(!content.contains("diacraft:s-Geometry-0"), "the copy keeps its own outline: {content}");
    assert!(!content.contains("fo:padding"), "{content}");
    same(margins(&read.doc, 0), UNSTATED, &content);
    same(margins(&read.doc, 1), UNSTATED, &content);
}
