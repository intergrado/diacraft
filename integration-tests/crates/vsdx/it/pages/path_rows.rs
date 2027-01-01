//! The rows of a path are counted from 1 by every way of writing a file: from the drawing alone, as a stencil, into a file that DiaCraft wrote, and into the file of another program.

use diacraft_doc::{Cell, CellAddr, Document, Owner, RowKey, SectionKey, Shape, ShapeRef, SheetRef, Value};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use diacraft_vsdx::{Kind, OriginalBytes, Variant, WriteOptions, paths_in_order, write_with};

use crate::support::saved::{Saved, from_the_model};
use crate::write::model::model_writer::{PAGE1, package};

const MASTER1: &str = concat!("/vis", "io/masters/master1.xml");

fn path(mut shape: ShapeBuilder, rows: &[u32]) -> ShapeBuilder {
    for ix in rows {
        shape =
            shape.row_type("Geometry", Some(0), RowKey::Ix(*ix), "LineTo").row_cell("Geometry", Some(0), RowKey::Ix(*ix), "X", &format!("{ix}.5"));
    }
    shape
}

/// A master with the rows 1, 2, 3, 5 and 6, a shape on it that has row 5 as its own, and a shape with rows from 0 that a formula of the first one names.
fn drawing() -> Document {
    let box_of = |id: u32| ShapeBuilder::new(id).cell("PinX", "2").cell("PinY", "2").cell("Width", "2").cell("Height", "1");
    let instance = path(box_of(1).master(4), &[5]).formula("Angle", "Sheet.2!Geometry1.X3*0", "0");
    DocBuilder::new()
        .master(4, MasterBuilder::new().name("Tag").shape(path(box_of(5), &[1, 2, 3, 5, 6])))
        .page(1, PageBuilder::new().name("P").cell("PageWidth", "11").cell("PageHeight", "8.5").shape(instance).shape(path(box_of(2), &[0, 1, 2, 3])))
        .build()
}

fn rows(shape: &Shape) -> Vec<(u32, String)> {
    let section = shape.sheet.section(&SectionKey::new("Geometry", Some(0))).unwrap();
    section.rows.iter().map(|row| (row.ix.unwrap(), row.cells.get("X").unwrap().value.as_ref().unwrap().text().to_owned())).collect()
}

fn on_the_page(doc: &Document, at: usize) -> &Shape {
    doc.pages.get(0).unwrap().shapes.get(at).unwrap()
}

fn counted(rows: &[(u32, &str)]) -> Vec<(u32, String)> {
    rows.iter().map(|(ix, x)| (*ix, (*x).to_owned())).collect()
}

fn assert_counted(doc: &Document) {
    assert_eq!(rows(doc.masters.get(0).unwrap().shapes.get(0).unwrap()), counted(&[(1, "1.5"), (2, "2.5"), (3, "3.5"), (4, "5.5"), (5, "6.5")]));
    assert_eq!(rows(on_the_page(doc, 0)), counted(&[(4, "5.5")]));
    assert_eq!(rows(on_the_page(doc, 1)), counted(&[(1, "0.5"), (2, "1.5"), (3, "2.5"), (4, "3.5")]));
    let formula = &on_the_page(doc, 0).sheet.cells.get("Angle").unwrap().formula;
    assert!(matches!(formula, diacraft_doc::FormulaSlot::Local(formula) if &*formula.source == "Sheet.2!Geometry1.X4*0"), "{formula:?}");
}

#[test]
fn a_file_made_from_the_drawing_counts_the_rows() {
    let doc = drawing();
    assert_counted(&from_the_model(&doc).document);
    for kind in [Kind::Drawing, Kind::Stencil, Kind::Template] {
        let options = WriteOptions { variant: Some(Variant { kind, macro_enabled: false }), ..WriteOptions::default() };
        assert_counted(&write_with(&doc, None, &options).unwrap().document);
        assert_counted(&paths_in_order(&doc, None, &options).unwrap());
    }
}

/// The drawing keeps its own numbers after the first save, and the file has the new ones.
#[test]
fn the_next_save_into_the_file_finds_the_paths_as_they_are() {
    let doc = drawing();
    let file = from_the_model(&doc);
    let again = file.save(&doc);
    for part in [PAGE1, MASTER1] {
        assert_eq!(package(&again.bytes).part(part).unwrap(), package(&file.bytes).part(part).unwrap(), "{part}");
    }
    assert_eq!((&again.document.pages, &again.document.masters), (&file.document.pages, &file.document.masters));
    assert_eq!(paths_in_order(&file.document, Some(&file.document), &WriteOptions::default()), None);

    let mut edited = doc.clone();
    let at = SheetRef::Shape(ShapeRef { owner: Owner::Page(1), path: vec![1] });
    let cell = CellAddr::in_row("Geometry", Some(0), RowKey::Ix(2), "X");
    edited.counted_mut(&at).unwrap().set_cell(&cell, Cell::constant(Value::from_text("77"))).unwrap();
    let edited = again.save(&edited);
    assert_eq!(rows(on_the_page(&edited.document, 1)), counted(&[(1, "0.5"), (2, "1.5"), (3, "77"), (4, "3.5")]));
    assert_eq!(rows(on_the_page(&edited.document, 0)), counted(&[(4, "5.5")]));
    assert_counted(&edited.save(&doc).document);
}

/// The unchanged drawing of another program is written as its file had it, and a drawing that no VSDX file held is DiaCraft's to number.
#[test]
fn an_unchanged_drawing_of_another_program_keeps_its_rows() {
    let row = |ix: u32| format!(r#"<Row T="LineTo" IX="{ix}"><Cell N="X" V="{ix}.5"/></Row>"#);
    let shape = format!(r#"<Shape ID="1" Type="Shape"><Section N="Geometry" IX="0">{}{}</Section></Shape>"#, row(1), row(3));
    let page = diacraft_testkit::package::PageSpec::new(1, "P").shapes(&shape);
    let theirs = Saved::opened(diacraft_testkit::package::VsdxBuilder::new().page(page).build());
    let unchanged = WriteOptions { content_unchanged: true, ..WriteOptions::default() };
    assert_eq!(paths_in_order(&theirs.document, None, &unchanged), None);
    assert!(paths_in_order(&theirs.document, None, &WriteOptions::default()).is_some());
    assert!(paths_in_order(&drawing(), None, &unchanged).is_some());
    let original = OriginalBytes { bytes: &theirs.bytes, baseline: None };
    let saved = write_with(&theirs.document, Some(&original), &WriteOptions::default()).unwrap();
    assert_eq!(rows(on_the_page(&saved.document, 0)), counted(&[(1, "1.5"), (3, "3.5")]));
}
