//! The way back of `draw:opacity` beside a gradient: a save says one opacity for the whole fill where every stop has the same
//! transparency, so that another program sees it too, and the drawing opens again with the same stops. Stops of different shares keep the opacity that the file
//! holds, and their own shares ride in DiaCraft's data.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, RowKey, SectionKey, Value};
use diacraft_odg::{OriginalPackage, WriteOptions, Written, write_with};

use crate::support::drawing::{Drawing, num, shape};
use crate::write::plan::write_core::{Open, open, open_bytes, part, set_num, shape_mut};

const GRADIENT: &str = r##"<draw:gradient draw:name="G" draw:style="linear" draw:start-color="#ff0000" draw:end-color="#0000ff"/>"##;

/// One rectangle with a gradient, at the opacity `opacity` (none when empty).
fn opened(opacity: &str) -> Open {
    let opacity = if opacity.is_empty() { String::new() } else { format!(r#" draw:opacity="{opacity}""#) };
    let auto = format!(
        r#"<style:style style:name="g" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:fill="gradient" draw:fill-gradient-name="G"{opacity}/></style:style>"#
    );
    let body = r#"<draw:rect draw:style-name="g" svg:x="2cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"/>"#;
    open(&Drawing::a4().common(GRADIENT).auto(&auto).page(body))
}

fn save(o: &Open) -> Written {
    write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default())
        .unwrap_or_else(|e| panic!("the save is refused: {e}"))
}

fn set_stop(doc: &mut Document, ix: u32, share: f64) {
    let id = shape(doc, 0, 0).id;
    let sheet = Arc::make_mut(&mut shape_mut(doc, 0, id).sheet);
    let at = CellAddr::in_row("FillGradient", None, RowKey::Ix(ix), "GradientStopColorTrans");
    sheet.set_cell(&at, Cell::constant(Value::number9(share))).unwrap();
}

fn set_share(doc: &mut Document, share: f64) {
    let id = shape(doc, 0, 0).id;
    set_num(shape_mut(doc, 0, id), "FillForegndTrans", share);
}

/// The transparency of each stop of the shape, its own cells.
fn stops(doc: &Document) -> Vec<Option<f64>> {
    let rows = shape(doc, 0, 0).sheet.section(&SectionKey::new("FillGradient", None)).expect("the stops");
    rows.rows.iter().filter(|r| !r.del).map(|r| r.cells.get("GradientStopColorTrans").and_then(|c| c.value.as_ref()?.number())).collect()
}

fn share(doc: &Document) -> f64 {
    num(shape(doc, 0, 0).sheet.cells.get(&CellName::new("FillForegndTrans")))
}

/// Saves, and opens the saved file again, which is saved a second time with the same bytes.
fn again(o: &Open) -> (String, Open) {
    let written = save(o);
    let content = part(&written.bytes, "content.xml");
    let back = open_bytes(written.bytes.clone());
    assert_eq!(save(&back).bytes, written.bytes, "a save with no change of the saved file");
    (content, back)
}

#[test]
fn a_save_with_no_change_keeps_a_gradient_and_its_opacity_byte_for_byte() {
    let o = opened("50%");
    let first = save(&o);
    assert_eq!(first.bytes, o.bytes);
    let back = open_bytes(first.bytes);
    assert_eq!(save(&back).bytes, o.bytes);
    assert_eq!(stops(&back.doc), [Some(0.5), Some(0.5)]);
}

#[test]
fn a_new_transparency_of_the_fill_is_the_opacity_of_the_gradient() {
    let mut o = opened("50%");
    set_share(&mut o.doc, 0.2);
    set_stop(&mut o.doc, 0, 0.2);
    set_stop(&mut o.doc, 1, 0.2);
    let (content, back) = again(&o);
    assert!(content.contains(r#"draw:opacity="80%""#), "{content}");
    assert_eq!(stops(&back.doc), [Some(0.2), Some(0.2)]);
    assert_eq!(share(&back.doc), 0.2);
}

#[test]
fn stops_that_are_all_alike_are_the_opacity() {
    let mut o = opened("50%");
    set_stop(&mut o.doc, 0, 0.25);
    set_stop(&mut o.doc, 1, 0.25);
    let (content, back) = again(&o);
    assert!(content.contains(r#"draw:opacity="75%""#), "{content}");
    assert_eq!(stops(&back.doc), [Some(0.25), Some(0.25)]);
    assert_eq!(share(&back.doc), 0.5, "the share of one color stays");
    // A gradient that had no opacity gets one.
    let mut o = opened("");
    set_stop(&mut o.doc, 0, 0.5);
    set_stop(&mut o.doc, 1, 0.5);
    let (content, back) = again(&o);
    assert!(content.contains(r#"draw:opacity="50%""#), "{content}");
    assert_eq!(stops(&back.doc), [Some(0.5), Some(0.5)]);
}

#[test]
fn stops_of_different_shares_keep_the_opacity_of_the_file() {
    let mut o = opened("50%");
    set_stop(&mut o.doc, 0, 0.2);
    let (content, back) = again(&o);
    assert!(content.contains(r#"draw:opacity="50%""#), "{content}");
    assert_eq!(stops(&back.doc), [Some(0.2), Some(0.5)]);
}

#[test]
fn a_share_of_one_color_that_the_stops_do_not_have_is_not_written_as_the_gradient_s_opacity() {
    let mut o = opened("50%");
    set_share(&mut o.doc, 0.1);
    let (content, back) = again(&o);
    assert!(content.contains(r#"draw:opacity="50%""#), "{content}");
    assert_eq!(stops(&back.doc), [Some(0.5), Some(0.5)]);
    assert_eq!(share(&back.doc), 0.1);
}

#[test]
fn a_gradient_made_solid_has_the_opacity_of_its_one_color() {
    let mut o = opened("50%");
    let id = shape(&o.doc, 0, 0).id;
    set_num(shape_mut(&mut o.doc, 0, id), "FillGradientEnabled", 0.0);
    set_stop(&mut o.doc, 0, 0.3);
    set_stop(&mut o.doc, 1, 0.3);
    let (content, back) = again(&o);
    assert!(content.contains(r#"draw:fill="solid""#) && content.contains(r#"draw:opacity="50%""#), "{content}");
    assert_eq!(share(&back.doc), 0.5);
}
