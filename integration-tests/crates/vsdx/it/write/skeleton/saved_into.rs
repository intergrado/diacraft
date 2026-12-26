//! What the first save of a new drawing stated for its file beside what the drawing holds (the attributes of `DocumentSettings`, its empty list of angles, the rows of the font table that only cells
//! name) stays in the file at the saves into it, for as long as the drawing says nothing else.
//!
//! Every input is built in code.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, DocumentEvent, FaceName, RawAttrs, RowKey, Shape, SnapWords, Value};
use diacraft_opc::xml::{self, El};
use diacraft_opc::{Limits, Package};
use diacraft_vsdx::{OriginalBytes, WriteOptions, Written, write_with};

const NOW: i64 = 1_700_000_000;
const EVENT: DocumentEvent = DocumentEvent { code: 1, action: 1, target: "Test", arguments: "/cmd=1" };
const ATTRIBUTES: [&str; 5] = ["TopPage", "DefaultTextStyle", "DefaultLineStyle", "DefaultFillStyle", "DefaultGuideStyle"];

fn write_new(doc: &Document) -> Written {
    write_with(doc, None, &WriteOptions { now: Some(NOW), ..WriteOptions::default() }).unwrap_or_else(|e| panic!("{e}"))
}

/// A save of `doc` into the file `written`, whose baseline is the model it handed back.
fn save(written: &Written, doc: &Document) -> Written {
    let original = OriginalBytes { bytes: &written.bytes, baseline: Some(&written.document) };
    write_with(doc, Some(&original), &WriteOptions { now: Some(NOW), ..WriteOptions::default() }).unwrap_or_else(|e| panic!("{e}"))
}

fn document_part(bytes: &[u8]) -> El {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    let name = package.parts().find(|name| name.ends_with("/document.xml")).expect("a document part").to_owned();
    xml::parse(package.part(&name).expect("listed")).unwrap()
}

fn settings(bytes: &[u8]) -> El {
    document_part(bytes).child("DocumentSettings").expect("the settings").clone()
}

fn faces_of(bytes: &[u8]) -> Vec<String> {
    let document = document_part(bytes);
    let table = document.child("FaceNames");
    table.map_or_else(Vec::new, |table| table.children_named("FaceName").filter_map(|face| face.attr("NameU").map(str::to_owned)).collect())
}

fn words(snap: &str) -> SnapWords {
    SnapWords { glue: Some("9".into()), snap: Some(snap.into()), extensions: Some("34".into()), ..SnapWords::default() }
}

/// `doc` with an entry in its event list, which the save into a file writes by making the unknown elements of the document anew.
fn with_an_event(mut doc: Document) -> Document {
    doc.add_events(&[EVENT]);
    doc
}

fn face(name: &str) -> FaceName {
    FaceName { name_u: Arc::from(name), raw: RawAttrs::new(), ext: Default::default() }
}

/// A new drawing with one shape whose words are in `font`, a face its table does not list.
fn a_drawing_with_a_face_named_by_a_cell(font: &str) -> Document {
    let mut doc = Document::new_blank();
    let mut shape = Shape::new(1);
    let address = CellAddr::in_row("Character", None, RowKey::Ix(0), "Font");
    Arc::make_mut(&mut shape.sheet).set_cell(&address, Cell::constant(Value::from_text(font))).unwrap();
    let mut page = (**doc.pages.get(0).expect("a page")).clone();
    page.shapes.push(Arc::new(shape));
    doc.pages.set(0, Arc::new(page)).unwrap();
    doc
}

#[test]
fn a_save_that_makes_the_unknown_elements_anew_keeps_what_the_first_save_stated_of_the_settings() {
    for words_of_the_drawing in [None, Some(words("65847"))] {
        let mut new = Document::new_blank();
        if let Some(words) = &words_of_the_drawing {
            new.set_snap_words(words);
        }
        let first = write_new(&new);
        let stated = settings(&first.bytes);
        for name in ATTRIBUTES {
            assert!(stated.attr(name).is_some(), "{name}");
        }
        let marked = with_an_event(new);
        let second = save(&first, &marked);
        assert!(document_part(&second.bytes).child("EventList").is_some(), "the entry is written");
        assert_eq!(settings(&second.bytes), stated);
        assert_eq!(settings(&save(&second, &marked).bytes), stated, "and a third save keeps them");
    }
}

#[test]
fn a_word_the_drawing_changes_is_written_into_settings_that_keep_the_rest() {
    let mut new = Document::new_blank();
    new.set_snap_words(&words("65847"));
    let first = write_new(&new);
    let mut marked = with_an_event(new);
    marked.set_snap_words(&words("65591"));
    let second = save(&first, &marked);
    let settings = settings(&second.bytes);
    for name in ATTRIBUTES {
        assert!(settings.attr(name).is_some(), "{name}");
    }
    assert_eq!(settings.child("SnapSettings").map(El::text).as_deref(), Some("65591"));
    assert!(settings.child("SnapAngles").is_some(), "the empty list of angles the first save stated");
}

#[test]
fn a_save_that_replaces_the_table_keeps_the_rows_of_the_faces_that_cells_still_name() {
    let drawing = a_drawing_with_a_face_named_by_a_cell("Arimo");
    let first = write_new(&drawing);
    assert_eq!(faces_of(&first.bytes), ["Arimo", "Calibri"]);
    let mut wider = drawing.clone();
    wider.fonts = Arc::new(vec![face("Carlito")]);
    let second = save(&first, &wider);
    assert_eq!(faces_of(&second.bytes), ["Arimo", "Calibri", "Carlito"]);
    let mut changed = a_drawing_with_a_face_named_by_a_cell("Carlito");
    changed.fonts = Arc::new(vec![face("Carlito"), face("Tinos")]);
    let third = save(&second, &changed);
    assert_eq!(faces_of(&third.bytes), ["Carlito", "Calibri", "Tinos"], "a face no cell names goes with the drawing's table");
}
