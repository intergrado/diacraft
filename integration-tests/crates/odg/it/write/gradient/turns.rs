//! The way back of the switch that turns a gradient with its shape through a save into an `.odg`: a gradient of another program has
//! it at 0 as long as DiaCraft's data says nothing of the gradient, and data that speaks of the gradient says the switch itself.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, RowKey, Value};
use diacraft_odg::{OriginalPackage, WriteOptions, Written, write_with};

use crate::support::drawing::{Drawing, num, shape};
use crate::write::plan::write_core::{Open, open, open_bytes, set_num, shape_mut};

const GRADIENT: &str = r##"<draw:gradient draw:name="G" draw:style="linear" draw:start-color="#ff0000" draw:end-color="#0000ff"/>"##;

/// One rectangle with a gradient of another program, turned by 90 degrees.
fn opened() -> Open {
    let auto = r#"<style:style style:name="g" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:fill="gradient" draw:fill-gradient-name="G"/></style:style>"#;
    let body = r#"<draw:rect draw:style-name="g" svg:width="4cm" svg:height="2cm" draw:transform="rotate (1.5707963267949) translate (6cm 10cm)"/>"#;
    open(&Drawing::a4().common(GRADIENT).auto(auto).page(body))
}

fn save(o: &Open) -> Written {
    write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default())
        .unwrap_or_else(|e| panic!("the save is refused: {e}"))
}

/// Saves, and opens the saved file again, which is saved a second time with the same bytes.
fn again(o: &Open) -> Open {
    let written = save(o);
    let back = open_bytes(written.bytes.clone());
    assert_eq!(save(&back).bytes, written.bytes, "a save with no change of the saved file");
    back
}

fn switch(doc: &Document) -> Option<f64> {
    shape(doc, 0, 0).sheet.cells.get(&CellName::new("RotateGradientWithShape")).map(|c| num(Some(c)))
}

fn set_stop(doc: &mut Document, ix: u32, share: f64) {
    let id = shape(doc, 0, 0).id;
    let sheet = Arc::make_mut(&mut shape_mut(doc, 0, id).sheet);
    let at = CellAddr::in_row("FillGradient", None, RowKey::Ix(ix), "GradientStopColorTrans");
    sheet.set_cell(&at, Cell::constant(Value::number9(share))).unwrap();
}

fn remove_switch(doc: &mut Document) {
    let id = shape(doc, 0, 0).id;
    Arc::make_mut(&mut shape_mut(doc, 0, id).sheet).cells.remove(&CellName::new("RotateGradientWithShape"));
}

#[test]
fn a_save_with_no_change_keeps_the_bytes_of_a_turned_shape_with_a_gradient() {
    let o = opened();
    assert_eq!(switch(&o.doc), Some(0.0));
    assert_eq!(save(&o).bytes, o.bytes);
}

#[test]
fn a_gradient_that_the_data_says_keeps_its_switch() {
    let mut o = opened();
    set_stop(&mut o.doc, 0, 0.2);
    assert_eq!(switch(&again(&o).doc), Some(0.0), "the switch of the gradient of the file, beside the data's stops");
    // A switch that was taken off is not given again: the data speaks of the gradient.
    let mut o = opened();
    set_stop(&mut o.doc, 0, 0.2);
    remove_switch(&mut o.doc);
    assert_eq!(switch(&again(&o).doc), None);
}

#[test]
fn a_switch_that_is_changed_alone_is_read_back() {
    let mut o = opened();
    let id = shape(&o.doc, 0, 0).id;
    set_num(shape_mut(&mut o.doc, 0, id), "RotateGradientWithShape", 1.0);
    assert_eq!(switch(&again(&o).doc), Some(1.0));
}
