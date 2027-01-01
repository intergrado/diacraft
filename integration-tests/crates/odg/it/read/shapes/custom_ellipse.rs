//! A `draw:custom-shape` whose geometry gives `draw:type="ellipse"` and no enhanced path: the ellipse that fills
//! its frame, with the rows of a `draw:ellipse` of that frame, and its save.

use crate::support::drawing::{Drawing, cell, close, cm, formula, num, only, row_cell, row_type, rows};
use crate::write::plan::write_core::{compare, content_changes, open, open_bytes, part, real, set_num, shape_mut};

const FRAME: &str = r#"svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="2cm""#;

fn ellipse_frame(ty: &str, geometry_attrs: &str) -> Drawing {
    Drawing::a4().page(&format!(
        r#"<draw:custom-shape {FRAME}><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="{ty}" {geometry_attrs}/></draw:custom-shape>"#
    ))
}

#[test]
fn an_ellipse_type_with_no_path_is_the_ellipse_of_its_frame() {
    let (doc, report) = ellipse_frame("ellipse", "").read();
    let s = only(&doc);
    assert_eq!(report.warned("unknown_shape_type"), 0);
    assert_eq!(report.boxed_shapes, 0);
    assert_eq!(rows(s, 0), 1, "one ellipse row");
    assert_eq!(row_type(s, 0, 1).as_deref(), Some("Ellipse"));
    let row = |name| row_cell(s, "Geometry", Some(0), 1, name);
    assert_eq!(formula(row("X")), Some("Width*0.5"));
    assert_eq!(formula(row("Y")), Some("Height*0.5"));
    assert_eq!(formula(row("A")), Some("Width"));
    assert_eq!(formula(row("B")), Some("Height*0.5"));
    assert_eq!(formula(row("C")), Some("Width*0.5"));
    assert_eq!(formula(row("D")), Some("Height"));
    close(num(row("X")), cm(2.0));
    close(num(row("Y")), cm(1.0));
    close(num(row("A")), cm(4.0));
    close(num(row("B")), cm(1.0));
    close(num(row("C")), cm(2.0));
    close(num(row("D")), cm(2.0));
}

#[test]
fn an_ellipse_type_keeps_the_text_area_that_its_geometry_states() {
    let (doc, _) = ellipse_frame("ellipse", r#"draw:text-areas="0 0 21600 10800""#).read();
    let s = only(&doc);
    assert_eq!(rows(s, 0), 1);
    assert_eq!(row_type(s, 0, 1).as_deref(), Some("Ellipse"));
    close(num(cell(s, "TxtHeight")), cm(1.0));
    close(num(cell(s, "TxtWidth")), cm(4.0));
    close(num(cell(s, "TxtPinY")), cm(1.5));
    close(num(cell(s, "TxtPinX")), cm(2.0));
}

#[test]
fn an_empty_path_of_an_ellipse_type_still_draws_nothing() {
    let (doc, report) = ellipse_frame("ellipse", r#"draw:enhanced-path="""#).read();
    let s = only(&doc);
    assert_eq!(rows(s, 0), 0, "the empty path gives no outline rows");
    assert_eq!(report.warned("unknown_shape_type"), 0);
    // An empty path of the extension's name is still a path the element states, so the type's ellipse does not stand in.
    let (doc, _) = Drawing::a4()
        .page(
            r#"<draw:custom-shape svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry xmlns:drawooo="http://openoffice.org/2010/draw" draw:type="ellipse" drawooo:enhanced-path=""/></draw:custom-shape>"#,
        )
        .read();
    assert_eq!(rows(only(&doc), 0), 5, "the frame's box as before");
}

#[test]
fn another_type_with_no_path_stays_the_frame_box() {
    let (doc, report) = ellipse_frame("mso-spt100", "").read();
    let s = only(&doc);
    assert_eq!(rows(s, 0), 5, "the frame's box");
    assert_eq!(row_type(s, 0, 1).as_deref(), Some("RelMoveTo"));
    assert_eq!(report.kept("shape_type"), 1);
    assert_eq!(report.boxed_shapes, 1);
    assert_eq!(report.warned("unknown_shape_type"), 1);
}

#[test]
fn an_ellipse_type_saves_with_no_change_as_the_bytes_were() {
    let o = open(&ellipse_frame("ellipse", ""));
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
    assert!(!saved.edited);
    assert_eq!(saved.bytes, o.bytes, "the file's own bytes");
}

#[test]
fn a_resized_ellipse_type_writes_its_frame_and_no_path() {
    let mut o = open(&ellipse_frame("ellipse", ""));
    {
        let s = shape_mut(&mut o.doc, 0, 1);
        for (name, value) in [("Width", cm(6.0)), ("Height", cm(3.0)), ("LocPinX", cm(3.0)), ("LocPinY", cm(1.5))] {
            set_num(s, name, value);
        }
    }
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
    assert!(saved.edited);
    let diff = compare(&o.bytes, &saved.bytes);
    let (changed, added, removed) = content_changes(&diff);
    assert_eq!((added, removed), (0, 0));
    assert_eq!(changed.len(), 1, "{changed:?}");
    assert!(changed[0].1.iter().all(|a| ["svg:x", "svg:y", "svg:width", "svg:height"].contains(&a.as_str())), "{changed:?}");
    let (before, after) = (part(&o.bytes, "content.xml"), part(&saved.bytes, "content.xml"));
    let expected = before.replacen(
        r#"svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="2cm""#,
        r#"svg:x="1cm" svg:y="1.5cm" svg:width="6cm" svg:height="3cm""#,
        1,
    );
    assert_ne!(expected, before);
    assert_eq!(after, expected, "the frame only, with the geometry element as the file wrote it");
    assert!(!after.contains("enhanced-path"), "no path is written: {after}");
    let back = open_bytes(saved.bytes);
    let s = only(&back.doc);
    assert_eq!(rows(s, 0), 1);
    assert_eq!(row_type(s, 0, 1).as_deref(), Some("Ellipse"));
    let row = |name| row_cell(s, "Geometry", Some(0), 1, name);
    assert_eq!(formula(row("X")), Some("Width*0.5"));
    assert_eq!(formula(row("A")), Some("Width"));
    assert_eq!(formula(row("D")), Some("Height"));
    close(num(row("X")), cm(3.0));
    close(num(row("Y")), cm(1.5));
    close(num(row("A")), cm(6.0));
    close(num(row("B")), cm(1.5));
    close(num(row("C")), cm(3.0));
    close(num(row("D")), cm(3.0));
}
