//! By what a drawing measures its lines, in DiaCraft's data of a VSDX file: a drawing measured by the font says so there, and every other file is the one it was.

use diacraft_doc::{Document, LineMeasure};
use diacraft_opc::{Limits as OpcLimits, Package};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, shape};
use diacraft_vsdx::{WriteOptions, write_with};

use crate::read_ok;

fn drawing() -> Document {
    read_ok(&VsdxBuilder::new().page(PageSpec::new(1, "One").shapes(&shape(1, &cell("PinX", "1")))).build()).0
}

fn write(doc: &Document) -> Vec<u8> {
    let options = WriteOptions { now: Some(1_700_000_000), content_unchanged: true, ..WriteOptions::default() };
    write_with(doc, None, &options).unwrap_or_else(|e| panic!("the writer refused: {e}")).bytes
}

#[test]
fn a_drawing_measured_by_the_font_comes_back_so() {
    let doc = Document { line_measure: LineMeasure::Font, ..drawing() };
    let (back, report) = read_ok(&write(&doc));
    assert_eq!(back.line_measure, LineMeasure::Font);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    // Saved again it is still so, and one that is measured by the size again leaves nothing of it.
    assert_eq!(read_ok(&write(&back)).0.line_measure, LineMeasure::Font);
    let again = Document { line_measure: LineMeasure::Size, ..back };
    assert_eq!(read_ok(&write(&again)).0.line_measure, LineMeasure::Size);
}

#[test]
fn a_drawing_measured_by_the_size_holds_no_data_of_diacraft_for_it() {
    let doc = drawing();
    assert_eq!(doc.line_measure, LineMeasure::Size);
    let package = Package::read(&write(&doc), &OpcLimits::default()).unwrap();
    assert!(package.parts().all(|part| !part.contains("solution")), "no solution part is made");
}
