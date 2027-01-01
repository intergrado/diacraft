//! What a save writes of a shape that came from DrawingML (item 1): its second path, which a reader takes before the first, and its view box of no size, whose
//! unit is a hundredth of a millimetre of the frame. Every outline is composed for the test.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, SectionKey, Shape, Value};

use crate::support::drawing::{Drawing, cell, close, cm, num, only, row_cell};
use crate::write::plan::write_core::{Open, move_by, num_of, open, open_bytes, part, real, set_num, shape_mut};
use crate::write::shapes::write_new::push_shape;

/// What the first path lacks: the second is a triangle, the first its first side.
const FIRST: &str = "M 0 0 L 1000 0 N";
const SECOND: &str = "M 0 0 L 1000 0 1000 500 Z N";

const AS_READ: [(f64, f64); 4] = [(0.0, 2.0), (1.0, 2.0), (1.0, 1.5), (0.0, 2.0)];
const WIDE: [(f64, f64); 4] = [(0.0, 2.0), (2.0, 2.0), (2.0, 1.5), (0.0, 2.0)];

/// A custom shape of 3 cm by 2 cm whose view box is of no size and whose sub-view size is 21600 by 21600, with a path in that size, a text area and a glue point in the frame's hundredths of a millimetre.
const SUB_VIEW: &str = r#"<draw:custom-shape draw:name="c" svg:x="1cm" svg:y="2cm" svg:width="3cm" svg:height="2cm"><text:p/><draw:enhanced-geometry xmlns:drawooo="http://openoffice.org/2010/draw" svg:viewBox="0 0 0 0" draw:type="ooxml-non-primitive" drawooo:sub-view-size="21600 21600" draw:text-areas="750 500 logwidth 1500" draw:glue-points="750 1000" draw:enhanced-path="M 0 0 L 10800 0 10800 10800 Z N"/></draw:custom-shape>"#;

const SUB_READ: [(f64, f64); 4] = [(0.0, 2.0), (1.5, 2.0), (1.5, 1.0), (0.0, 2.0)];
const SUB_WIDE: [(f64, f64); 4] = [(0.0, 2.0), (3.0, 2.0), (3.0, 1.0), (0.0, 2.0)];

/// A shape of 3 cm by 2 cm with both paths.
fn drawn() -> Open {
    open(&Drawing::a4().page(&format!(
        r#"<draw:custom-shape draw:name="c" svg:x="1cm" svg:y="2cm" svg:width="3cm" svg:height="2cm"><text:p/><draw:enhanced-geometry xmlns:drawooo="http://openoffice.org/2010/draw" svg:viewBox="0 0 0 0" draw:type="ooxml-non-primitive" draw:enhanced-path="{FIRST}" drawooo:enhanced-path="{SECOND}"/></draw:custom-shape>"#
    )))
}

/// The corners of the outline, in centimetres from the bottom left of the frame.
fn corners(shape: &Shape) -> Vec<(f64, f64)> {
    let section = shape.sheet.section(&SectionKey::new("Geometry", Some(0))).unwrap();
    section.rows.iter().map(|row| (num(row.cells.get("X")) * 2.54, num(row.cells.get("Y")) * 2.54)).collect()
}

fn assert_corners(shape: &Shape, wanted: &[(f64, f64)]) {
    let found = corners(shape);
    assert_eq!(found.len(), wanted.len(), "{found:?}");
    assert!(found.iter().zip(wanted).all(|(a, b)| (a.0 - b.0).abs() < 1e-5 && (a.1 - b.1).abs() < 1e-5), "{found:?} is not {wanted:?}");
}

/// Makes the shape twice as wide, as a drag of its side in the engine does: every cell that follows the width has its new value.
fn widen(shape: &mut Shape) {
    for cell in ["Width", "LocPinX"] {
        let was = num_of(shape, cell);
        set_num(shape, cell, was * 2.0);
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Geometry") {
        for row in Arc::make_mut(section).rows.iter_mut() {
            if let Some(cell) = Arc::make_mut(row).cells.get_mut("X") {
                cell.value = Value::from_number(num(Some(cell)) * 2.0);
            }
        }
    }
}

fn saved(o: &Open) -> (String, Document) {
    let written = real(&o.doc, &o.bytes, &o.index).unwrap();
    let back = open_bytes(written.bytes);
    assert!(!real(&back.doc, &back.bytes, &back.index).unwrap().edited, "a save of what was saved");
    (part(&back.bytes, "content.xml"), back.doc)
}

#[test]
fn a_moved_shape_keeps_both_paths_and_its_view_box() {
    let mut o = drawn();
    let id = only(&o.doc).id;
    assert_corners(only(&o.doc), &AS_READ);
    move_by(&mut o.doc, 0, id, 1.0, 0.0);
    let (content, back) = saved(&o);
    for kept in [format!(r#"draw:enhanced-path="{FIRST}""#), format!(r#"drawooo:enhanced-path="{SECOND}""#), r#"svg:viewBox="0 0 0 0""#.to_owned()] {
        assert!(content.contains(&kept), "{kept} in {content}");
    }
    assert_corners(only(&back), &AS_READ);
}

#[test]
fn a_resized_shape_is_given_a_view_box_with_the_size_it_had() {
    let mut o = drawn();
    let id = only(&o.doc).id;
    widen(shape_mut(&mut o.doc, 0, id));
    let (content, back) = saved(&o);
    assert!(!content.contains(r#"svg:viewBox="0 0 0 0""#) && content.contains(SECOND), "{content}");
    assert_corners(only(&back), &WIDE);
}

#[test]
fn a_copy_of_another_size_draws_the_same_outline_at_that_size() {
    let mut o = drawn();
    let mut copy = only(&o.doc).clone();
    copy.id = 77;
    copy.name = Some(Arc::from("copy"));
    copy.name_u = None;
    widen(&mut copy);
    push_shape(&mut o.doc, copy);
    let (_, back) = saved(&o);
    let shapes = &back.pages.get(0).unwrap().shapes;
    assert_corners(shapes.get(0).unwrap(), &AS_READ);
    assert_corners(shapes.get(1).unwrap(), &WIDE);
}

#[test]
fn an_edited_outline_is_written_in_the_first_path_and_the_second_is_taken_out() {
    let mut o = drawn();
    let id = only(&o.doc).id;
    {
        let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
        let section = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Geometry").unwrap();
        let row = Arc::make_mut(section).rows.get_mut(1).unwrap();
        Arc::make_mut(row).cells.insert(CellName::new("X"), Cell::constant(Value::from_number(2.0 / 2.54).unwrap()));
    }
    let (content, back) = saved(&o);
    assert!(!content.contains("drawooo:enhanced-path") && !content.contains(FIRST), "{content}");
    assert!(content.contains(r#"svg:viewBox="0 0 0 0""#), "the frame has the size it had: {content}");
    assert_corners(only(&back), &[(0.0, 2.0), (2.0, 2.0), (1.0, 1.5), (0.0, 2.0)]);
}

/// A shape of 3 cm by 2 cm whose geometry names the size of the frame wherever a program may, with these view box and more declarations.
fn named_everywhere(view: &str) -> Open {
    open(&Drawing::a4().page(&format!(
        r#"<draw:custom-shape draw:name="c" svg:x="1cm" svg:y="2cm" svg:width="3cm" svg:height="2cm"><text:p/><draw:enhanced-geometry xmlns:drawooo="http://openoffice.org/2010/draw" svg:viewBox="{view}" draw:type="ooxml-non-primitive" draw:text-areas="0 0 logwidth ?logheight" draw:glue-points="?logwidth 0 logwidth logheight" draw:enhanced-path="M 0 0 L logwidth 0 N" drawooo:enhanced-path="M 0 0 L logwidth 0 ?logwidth logheight Z N"><draw:equation draw:name="logwidth" draw:formula="logwidth/2"/><draw:equation xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" draw:name="logheight" draw:formula='min(logwidth,logheight)-?logwidth/logwidths'/><draw:handle draw:handle-position="?logwidth logheight" draw:handle-range-x-maximum="logwidth"/><ext:equation xmlns:ext="urn:example:extension:of:somebody:else" ext:formula="logwidth"/></draw:enhanced-geometry></draw:custom-shape>"#
    )))
}

/// The geometry element of the only shape of `content`, with what it holds.
fn geometry(content: &str) -> &str {
    content.split_once("<draw:enhanced-geometry ").unwrap().1.split_once("</draw:enhanced-geometry>").unwrap().0
}

/// **A box that is given a size is named by its own words**: the size of the frame is another number from then on. The names of equations, longer words and other programs' attributes stay.
#[test]
fn a_box_that_is_given_a_size_is_named_for_the_size_of_the_frame() {
    let mut o = named_everywhere("0 0 0 0");
    let id = only(&o.doc).id;
    widen(shape_mut(&mut o.doc, 0, id));
    let (content, _) = saved(&o);
    let found = geometry(&content);
    for wanted in [
        r#"draw:text-areas="0 0 width ?logheight""#,
        r#"draw:glue-points="?logwidth 0 width height""#,
        r#" draw:enhanced-path="M 0 0 L width 0 N""#,
        r#"drawooo:enhanced-path="M 0 0 L width 0 ?logwidth height Z N""#,
        r#"draw:name="logwidth" draw:formula="width/2""#,
        r#"draw:name="logheight" draw:formula='min(width,height)-?logwidth/logwidths'"#,
        r#"draw:handle-position="?logwidth height" draw:handle-range-x-maximum="width""#,
        r#"ext:formula="logwidth""#,
    ] {
        assert!(found.contains(wanted), "{wanted} in {found}");
    }
}

/// A side that has a size of its own keeps it, and the size of the frame along it stays what it is.
#[test]
fn a_side_with_a_size_keeps_the_size_of_the_frame_beside_it() {
    let mut o = named_everywhere("0 0 700 0");
    let id = only(&o.doc).id;
    widen(shape_mut(&mut o.doc, 0, id));
    let (content, _) = saved(&o);
    let found = geometry(&content);
    for wanted in [r#"draw:formula="logwidth/2""#, "min(logwidth,height)-?logwidth/logwidths", r#"draw:text-areas="0 0 logwidth ?logheight""#] {
        assert!(found.contains(wanted), "{wanted} in {found}");
    }
}

/// A shape that is only moved is still named by the size of its frame, byte for byte.
#[test]
fn a_moved_shape_keeps_the_size_of_the_frame_in_its_equations() {
    let mut o = named_everywhere("0 0 0 0");
    let was = geometry(&part(&o.bytes, "content.xml")).to_owned();
    let id = only(&o.doc).id;
    move_by(&mut o.doc, 0, id, 1.0, 0.0);
    let (content, _) = saved(&o);
    assert_eq!(geometry(&content), was);
}

fn sub_view_shape() -> Open {
    open(&Drawing::a4().page(SUB_VIEW))
}

#[test]
fn a_sub_view_shape_saved_without_a_change_keeps_its_bytes() {
    let o = sub_view_shape();
    let written = real(&o.doc, &o.bytes, &o.index).unwrap();
    assert!(!written.edited);
    assert_eq!(written.bytes, o.bytes);
}

#[test]
fn a_wider_sub_view_shape_keeps_its_path_and_stretches_its_outline_and_words() {
    let mut o = sub_view_shape();
    let id = only(&o.doc).id;
    assert_corners(only(&o.doc), &SUB_READ);
    widen(shape_mut(&mut o.doc, 0, id));
    let (content, back) = saved(&o);
    assert!(content.contains(r#"svg:viewBox="0 0 0 0""#), "{content}");
    assert!(content.contains(SUB_VIEW.split("draw:enhanced-path=").nth(1).unwrap().split('"').nth(1).unwrap()), "{content}");
    assert_corners(only(&back), &SUB_WIDE);
    let s = only(&back);
    close(num(cell(s, "TxtWidth")), cm(4.5));
    close(num(cell(s, "TxtPinX")), cm(3.75));
    close(num(cell(s, "TxtPinY")), cm(1.0));
    close(num(row_cell(s, "Connection", None, 4, "X")), cm(1.5));
    close(num(row_cell(s, "Connection", None, 4, "Y")), cm(1.0));
}
