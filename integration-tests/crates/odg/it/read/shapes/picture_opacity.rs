//! A see-through picture: `draw:image-opacity` on the frame's own automatic graphic style is the cell `Transparency`, which is written back the same way.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Shape};
use diacraft_odg::{WriteOptions, write_with};

use crate::support::drawing::{Drawing, cell, close, only};
use crate::write::plan::write_core::{Open, has_part, move_by, open, open_bytes, part, real, shape_mut};

const PNG: [u8; 9] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 7];

const FRAME: &str = r#"<draw:frame draw:style-name="gr1" svg:x="2cm" svg:y="2cm" svg:width="3cm" svg:height="2cm"><draw:image xlink:href="Pictures/p0.png"/></draw:frame>"#;

/// A graphic style named `name` with `properties` on it, and `parent` when it is not empty.
fn style(name: &str, parent: &str, properties: &str) -> String {
    let parent = if parent.is_empty() { String::new() } else { format!(r#" style:parent-style-name="{parent}""#) };
    format!(r#"<style:style style:name="{name}" style:family="graphic"{parent}><style:graphic-properties {properties}/></style:style>"#)
}

/// A drawing whose one frame holds a PNG.
fn framed(page: &str) -> Drawing {
    let mut drawing = Drawing::a4().page(page);
    drawing.files.push(("Pictures/p0.png".to_owned(), PNG.to_vec()));
    drawing
}

/// A picture whose own automatic graphic style `gr1` has `properties`.
fn picture(properties: &str) -> Drawing {
    framed(FRAME).auto(&style("gr1", "", properties))
}

/// The number of the cell `Transparency` of `shape`, `None` when the shape has none.
fn transparency(shape: &Shape) -> Option<f64> {
    cell(shape, "Transparency").and_then(|c| c.value.as_ref()?.number())
}

fn of(drawing: &Drawing) -> Option<f64> {
    transparency(only(&drawing.read().0))
}

#[test]
fn image_opacity_on_the_frames_own_style_is_the_transparency_of_the_picture() {
    let cases = [
        ("70%", Some(0.3)),
        ("0%", Some(1.0)),
        ("33.4%", Some(0.67)),
        ("12.5%", Some(0.87)),
        ("70", Some(0.3)),
        ("", Some(1.0)),
        ("100%", None),
        ("130%", None),
        ("-20%", None),
        ("x", None),
    ];
    for (said, wanted) in cases {
        let got = of(&picture(&format!(r#"draw:image-opacity="{said}""#)));
        match wanted {
            Some(wanted) => close(got.unwrap_or_else(|| panic!("{said:?}: no cell")), wanted),
            None => assert_eq!(got, None, "{said:?}"),
        }
    }
    assert_eq!(of(&picture(r#"draw:fill="none""#)), None, "no attribute");
}

#[test]
fn image_opacity_counts_on_the_frames_own_style_alone() {
    const OPACITY: &str = r#"draw:image-opacity="70%""#;
    let parent = framed(FRAME).auto(&style("gr1", "base", r#"draw:fill="none""#)).common(&style("base", "", OPACITY));
    let standard = framed(FRAME).auto(&style("gr1", "standard", r#"draw:fill="none""#)).common(&style("standard", "", OPACITY));
    let default = framed(FRAME)
        .auto(&style("gr1", "", r#"draw:fill="none""#))
        .common(&format!(r#"<style:default-style style:family="graphic"><style:graphic-properties {OPACITY}/></style:default-style>"#));
    let named = framed(FRAME).common(&style("gr1", "", OPACITY));
    for (what, drawing) in [("the parent", parent), ("standard", standard), ("the default style", default), ("a common style", named)] {
        assert_eq!(of(&drawing), None, "{what}");
    }
}

#[test]
fn image_opacity_does_nothing_to_a_shape_that_is_no_picture_and_opacity_nothing_to_a_picture() {
    let rect = Drawing::a4().page(r#"<draw:rect draw:style-name="gr1" svg:x="2cm" svg:y="2cm" svg:width="3cm" svg:height="2cm"/>"#).auto(&style(
        "gr1",
        "",
        r#"draw:image-opacity="70%""#,
    ));
    assert_eq!(of(&rect), None);
    assert_eq!(of(&picture(r#"draw:opacity="70%""#)), None);
}

/// Sets the cell `Transparency` of the only shape of `o` to `value`, or takes it away.
fn set(o: &mut Open, value: Option<f64>) {
    let id = only(&o.doc).id;
    let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
    match value {
        Some(value) => {
            sheet.cells.insert(CellName::new("Transparency"), Cell::number(value));
        }
        None => {
            sheet.cells.remove(&CellName::new("Transparency"));
        }
    }
}

/// The text of the whole of what `o` holds after a save of it, and the save read back.
fn saved(o: &Open) -> (String, Document) {
    let written = real(&o.doc, &o.bytes, &o.index).unwrap();
    let back = open_bytes(written.bytes.clone()).doc;
    (part(&written.bytes, "content.xml"), back)
}

#[test]
fn a_save_with_no_change_keeps_the_bytes_of_a_see_through_picture() {
    let o = open(&picture(r#"draw:image-opacity="70%""#));
    let written = real(&o.doc, &o.bytes, &o.index).unwrap();
    assert!(!written.edited);
    assert_eq!(written.bytes, o.bytes);
}

#[test]
fn a_save_that_leaves_the_transparency_alone_leaves_the_attribute_as_it_is_written() {
    let mut o = open(&picture(r#"draw:image-opacity="33.4%""#));
    let id = only(&o.doc).id;
    move_by(&mut o.doc, 0, id, 1.0, 1.0);
    let (content, back) = saved(&o);
    assert!(content.contains(r#"draw:image-opacity="33.4%""#), "{content}");
    close(transparency(only(&back)).expect("a cell"), 0.67);
}

#[test]
fn a_new_file_says_the_transparency_on_the_frames_own_style_and_reads_it_back() {
    let mut o = open(&picture(r#"draw:fill="none""#));
    set(&mut o, Some(0.25));
    let written = write_with(&o.doc, None, &WriteOptions::default()).unwrap();
    let content = part(&written.bytes, "content.xml");
    assert!(content.contains(r#"draw:image-opacity="75%""#), "{content}");
    assert!(!content.contains("Transparency"), "the cell is not carried twice: {content}");
    if has_part(&written.bytes, "DiaCraft/document.xml") {
        let data = part(&written.bytes, "DiaCraft/document.xml");
        assert!(!data.contains("Transparency"), "the cell is not carried twice: {data}");
    }
    let back = open_bytes(written.bytes).doc;
    close(transparency(only(&back)).expect("a cell"), 0.25);
}

#[test]
fn a_change_of_the_cell_in_a_file_is_written_into_the_frames_style() {
    let mut o = open(&picture(r#"draw:image-opacity="70%""#));
    set(&mut o, Some(0.5));
    let (content, back) = saved(&o);
    assert!(content.contains(r#"draw:image-opacity="50%""#), "{content}");
    close(transparency(only(&back)).expect("a cell"), 0.5);
    set(&mut o, Some(0.0));
    let (content, back) = saved(&o);
    assert!(!content.contains("draw:image-opacity") || content.contains(r#"draw:image-opacity="100%""#), "{content}");
    assert_eq!(transparency(only(&back)).filter(|t| *t != 0.0), None);
    set(&mut o, None);
    let (content, back) = saved(&o);
    assert!(!content.contains("draw:image-opacity"), "{content}");
    assert_eq!(transparency(only(&back)), None);
}

#[test]
fn a_cell_set_on_a_picture_of_a_file_that_says_none_is_written_and_a_cell_of_zero_is_not() {
    let mut o = open(&picture(r#"draw:fill="none""#));
    set(&mut o, Some(0.25));
    let (content, back) = saved(&o);
    assert!(content.contains(r#"draw:image-opacity="75%""#), "{content}");
    close(transparency(only(&back)).expect("a cell"), 0.25);
    let mut o = open(&picture(r#"draw:fill="none""#));
    set(&mut o, Some(0.0));
    let (content, _) = saved(&o);
    assert!(!content.contains("draw:image-opacity"), "{content}");
}
