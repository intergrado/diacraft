//! An arc of another program's drawing, saved again: unchanged it goes back byte for byte, and an arrowhead given to one of its ends is written at that end of the file's arc (the file's
//! `draw:marker-start` stands at the arc's end angle, where the outline begins).

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Value};
use diacraft_odg::{OriginalPackage, WriteOptions, Written, write_with};

use crate::support::drawing::{Drawing, cell, num};
use crate::write::plan::write_core::{Open, open, open_bytes, part, shape_mut};

const STYLE: &str = r##"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:stroke="solid" svg:stroke-width="0.05cm" svg:stroke-color="#000000" draw:fill="none"/></style:style>"##;

fn drawing() -> Open {
    let arcs: String = [("0.5cm", 0.0, 90.0), ("5cm", 90.0, 0.0), ("9.5cm", 206.0, 151.83)]
        .iter()
        .enumerate()
        .map(|(i, (x, start, end))| {
            format!(
                r#"<draw:ellipse draw:name="arc{i}" draw:style-name="gr1" svg:width="4cm" svg:height="2.5cm" svg:x="{x}" svg:y="1cm" draw:kind="arc" draw:start-angle="{start}" draw:end-angle="{end}"/>"#
            )
        })
        .collect();
    open(&Drawing::a4().auto(STYLE).page(&arcs))
}

fn save(o: &Open) -> Written {
    write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default()).expect("a save")
}

/// The arc of the drawing's first shape of that name, and the arrow of one of its ends.
fn named<'a>(doc: &'a Document, name: &str) -> &'a diacraft_doc::Shape {
    doc.pages.get(0).unwrap().shapes.iter().find(|s| s.name.as_deref() == Some(name)).expect("the shape")
}

fn arrow(doc: &Document, name: &str, end: &str) -> f64 {
    cell(named(doc, name), end).map_or(0.0, |c| num(Some(c)))
}

#[test]
fn a_save_without_a_change_keeps_the_arcs_byte_for_byte() {
    let o = drawing();
    assert_eq!(save(&o).bytes, o.bytes);
}

#[test]
fn an_arrowhead_given_to_the_beginning_of_an_arc_is_the_marker_start_of_the_file() {
    let mut o = drawing();
    let id = named(&o.doc, "arc0").id;
    let s = shape_mut(&mut o.doc, 0, id);
    Arc::make_mut(&mut s.sheet).cells.insert(CellName::new("BeginArrow"), Cell::constant(Value::from_number(4.0).expect("a number")));
    let saved = save(&o);
    let content = part(&saved.bytes, "content.xml");
    assert!(content.contains("draw:marker-start=") && !content.contains("draw:marker-end="), "{content}");
    // The arc is still the arc of the file.
    assert!(content.contains(r#"draw:start-angle="0" draw:end-angle="90""#), "{content}");
    let back = open_bytes(saved.bytes);
    assert_eq!(arrow(&back.doc, "arc0", "BeginArrow"), 4.0);
    assert_eq!(arrow(&back.doc, "arc0", "EndArrow"), 0.0);
}
