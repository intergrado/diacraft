//! The unit system a drawing written as a new file states: `IsMetric` is true for a metric drawing.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, RawAttrs, RawElement, VsdxHeld};
use diacraft_opc::{Limits, Package};
use diacraft_vsdx::{WriteOptions, write_with};

/// A blank drawing whose drawing scale and page scale show the unit `unit`.
fn drawing_in(unit: &str) -> Document {
    let mut doc = Document::new_blank();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let sheet = Arc::make_mut(&mut page.sheet);
    for name in ["DrawingScale", "PageScale"] {
        let cell = sheet.cell(name).cloned().unwrap().with_unit(unit);
        sheet.set_cell(&CellAddr::direct(name), cell).unwrap();
    }
    doc
}

/// The text of `IsMetric` in the file `doc` is first written as.
fn is_metric(doc: &Document) -> String {
    let bytes = write_with(doc, None, &WriteOptions::default()).unwrap().bytes;
    let package = Package::read(&bytes, &Limits::default()).unwrap();
    let root = diacraft_container::xml::parse(package.part("/docProps/custom.xml").unwrap()).unwrap();
    let property = root.elements().find(|p| p.attr("name") == Some("IsMetric")).unwrap();
    property.elements().next().unwrap().text()
}

#[test]
fn a_metric_drawing_says_it_is_metric_and_a_us_one_that_it_is_not() {
    for (unit, want) in [("MM", "true"), ("CM", "true"), ("IN", "false"), ("FT", "false")] {
        let mut doc = drawing_in(unit);
        assert_eq!(is_metric(&doc), want, "{unit}: a new drawing");
        // A drawing whose window settings were set is written from the model by another writer.
        let windows = RawElement { name: Arc::from("Windows"), attrs: RawAttrs::new(), children: Vec::new() };
        doc.vsdx = Some(Arc::new(VsdxHeld { windows: Some(Arc::new(windows)), ..VsdxHeld::default() }));
        assert_eq!(is_metric(&doc), want, "{unit}: a drawing with window settings");
    }
}
