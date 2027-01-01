//! A shape with `draw:fit-to-contour`, saved again: the file keeps the attribute and its alignment.

use diacraft_odg::{OriginalPackage, WriteOptions, write_with};

use crate::support::drawing::{Drawing, cell, num, shape};
use crate::write::plan::write_core::{open, open_bytes, part, set_num, shape_mut};

const STYLES: &str = r##"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:stroke="solid" draw:fill="none" draw:textarea-vertical-align="middle" draw:fit-to-contour="true"/></style:style>"##;

fn drawing() -> crate::write::plan::write_core::Open {
    let body = r#"<draw:rect draw:style-name="gr1" svg:width="4cm" svg:height="3cm" svg:x="1cm" svg:y="1cm"><text:p>Words longer than the box of the shape is wide</text:p></draw:rect>"#;
    open(&Drawing::a4().auto(STYLES).page(body))
}

#[test]
fn a_save_keeps_the_contour_and_the_alignment_of_the_file() {
    let mut o = drawing();
    let original = OriginalPackage { bytes: &o.bytes, index: &o.index };
    assert_eq!(write_with(&o.doc, Some(&original), &WriteOptions::default()).expect("a save").bytes, o.bytes);

    // A move changes the place alone.
    let id = shape(&o.doc, 0, 0).id;
    let pin = num(cell(shape(&o.doc, 0, 0), "PinX"));
    set_num(shape_mut(&mut o.doc, 0, id), "PinX", pin + 1.0);
    let saved = write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default()).expect("a save");
    let content = part(&saved.bytes, "content.xml");
    assert!(content.contains(r#"draw:textarea-vertical-align="middle""#) && content.contains(r#"draw:fit-to-contour="true""#), "{content}");
    let back = open_bytes(saved.bytes);
    let s = shape(&back.doc, 0, 0);
    assert_eq!((num(cell(s, "VerticalAlign")), num(cell(s, "LeftMargin"))), (0.0, 0.0));
}
