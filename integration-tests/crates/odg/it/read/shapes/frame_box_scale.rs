//! A view box of no size in a drawing with a scale: one unit of the outline is a hundredth of a millimetre **of the frame on paper**, and the size that a formula
//! names is that size too.
//!
//! **The oracle is the same markup with no scale**: the outline and the frame grow alike, so the outline is the same share of the frame.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, SectionKey, Shape, Value};

use crate::package::flat_write::second_save_is_no_edit;
use crate::support::drawing::{Drawing, num, only, settings};
use crate::write::plan::write_core::{Open, move_by, num_of, open, open_bytes, part, real, set_num, shape_mut};

/// An outline that fills the frame of 3 cm by 2 cm.
const FULL: &str = "M 0 0 L 3000 0 3000 2000 0 2000 Z N";

/// An outline up to the middle of the width, which formulas name, at the height of the frame.
const NAMED: &str = r#"draw:enhanced-path="M 0 0 L ?f0 0 ?f0 logheight 0 logheight Z N"><draw:equation draw:name="f0" draw:formula="logwidth/2"/"#;

/// A custom shape of 3 cm by 2 cm with the geometry whose attributes and elements are `geometry`, in a drawing of 1 to `scale`.
fn drawing(geometry: &str, scale: Option<u32>) -> Drawing {
    let item = |name: &str, value: u32| format!(r#"<config:config-item config:name="{name}" config:type="int">{value}</config:config-item>"#);
    let mut d = Drawing::a4().page(&format!(
        r#"<draw:custom-shape svg:x="1cm" svg:y="2cm" svg:width="3cm" svg:height="2cm"><text:p/><draw:enhanced-geometry {geometry}></draw:enhanced-geometry></draw:custom-shape>"#
    ));
    d.settings = scale.map(|to| settings(&(item("ScaleNumerator", 1) + &item("ScaleDenominator", to))));
    d
}

/// The geometry of a shape that came from DrawingML with the view box `view_box`.
fn of_drawingml(view_box: &str, rest: &str) -> String {
    format!(r#"svg:viewBox="{view_box}" draw:type="ooxml-non-primitive" {rest}"#)
}

fn path(path: &str) -> String {
    format!(r#"draw:enhanced-path="{path}""#)
}

/// The corners of the outline as shares of the width and the height of the frame.
fn shares(shape: &Shape) -> Vec<(f64, f64)> {
    let of = |name: &str| num(shape.sheet.cell(name));
    let section = shape.sheet.section(&SectionKey::new("Geometry", Some(0))).expect("an outline");
    section.rows.iter().map(|row| (num(row.cells.get("X")) / of("Width"), num(row.cells.get("Y")) / of("Height"))).collect()
}

#[track_caller]
fn assert_shares(found: &[(f64, f64)], wanted: &[(f64, f64)]) {
    assert_eq!(found.len(), wanted.len(), "{found:?} is not {wanted:?}");
    assert!(found.iter().zip(wanted).all(|(a, b)| (a.0 - b.0).abs() < 1e-5 && (a.1 - b.1).abs() < 1e-5), "{found:?} is not {wanted:?}");
}

/// The shares of the shape of `geometry` in a drawing of 1 to `scale`.
fn read_shares(geometry: &str, scale: Option<u32>) -> Vec<(f64, f64)> {
    shares(only(&drawing(geometry, scale).read().0))
}

/// The width of the outline that `shares` are of, as a share of the frame.
fn widest(shares: &[(f64, f64)]) -> f64 {
    shares.iter().fold(0.0, |most, corner| corner.0.max(most))
}

#[test]
fn a_box_of_no_size_counts_in_the_frame_on_paper() {
    for view_box in ["0 0 0 0", "0 0 0 2000", "0 0 3000 0"] {
        let geometry = of_drawingml(view_box, &path(FULL));
        let real_size = read_shares(&geometry, None);
        assert!((widest(&real_size) - 1.0).abs() < 1e-5, "{view_box}: {real_size:?}");
        for scale in [10, 50] {
            assert_shares(&read_shares(&geometry, Some(scale)), &real_size);
        }
    }
}

#[test]
fn a_size_that_a_formula_names_is_the_one_on_paper() {
    let geometry = of_drawingml("0 0 0 0", NAMED);
    let real_size = read_shares(&geometry, None);
    assert!((widest(&real_size) - 0.5).abs() < 1e-5, "{real_size:?}");
    assert_shares(&read_shares(&geometry, Some(10)), &real_size);
}

/// **A name with `?` before it is the file's own equation**, whatever it is named.
#[test]
fn an_equation_named_as_a_size_is_the_files_own() {
    let geometry = of_drawingml(
        "0 0 21600 21600",
        r#"draw:enhanced-path="M 0 0 L ?f0 0 ?f0 ?f1 0 ?f1 Z N"><draw:equation draw:name="logwidth" draw:formula="10800"/><draw:equation draw:name="logheight" draw:formula="21600"/><draw:equation draw:name="f0" draw:formula="?logwidth"/><draw:equation draw:name="f1" draw:formula="?logheight"/"#,
    );
    let real_size = read_shares(&geometry, None);
    assert!((widest(&real_size) - 0.5).abs() < 1e-5, "{real_size:?}");
    assert_shares(&read_shares(&geometry, Some(10)), &real_size);
}

/// Saves what `o` holds, and reads the file that the save made. A save of that file, unedited, is no edit.
fn saved(o: &Open) -> (String, Document) {
    let written = real(&o.doc, &o.bytes, &o.index).expect("the save");
    second_save_is_no_edit(&o.doc, &written);
    let back = open_bytes(written.bytes);
    assert!(!real(&back.doc, &back.bytes, &back.index).expect("a save of the file read again").edited, "a save of what was saved");
    (part(&back.bytes, "content.xml"), back.doc)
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

/// Gives the first page the scale of 1 to `to`.
fn set_scale(doc: &mut Document, to: f64) {
    let sheet = Arc::make_mut(&mut Arc::make_mut(doc.pages.get_mut(0).expect("a page")).sheet);
    for (name, value) in [("PageScale", 1.0), ("DrawingScale", to)] {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_number(value).expect("a number")).with_unit("IN"));
    }
}

#[test]
fn a_shape_moved_in_a_scaled_drawing_keeps_its_box() {
    let geometry = of_drawingml("0 0 0 0", NAMED);
    let mut o = open(&drawing(&geometry, Some(10)));
    let (id, wanted) = (only(&o.doc).id, read_shares(&geometry, None));
    move_by(&mut o.doc, 0, id, 1.0, 0.0);
    let (content, back) = saved(&o);
    assert!(content.contains(r#"svg:viewBox="0 0 0 0""#) && content.contains(r#"draw:formula="logwidth/2""#), "{content}");
    assert_shares(&shares(only(&back)), &wanted);
}

#[test]
fn a_shape_resized_in_a_scaled_drawing_keeps_its_outline() {
    let mut o = open(&drawing(&of_drawingml("0 0 0 0", NAMED), Some(10)));
    let id = only(&o.doc).id;
    widen(shape_mut(&mut o.doc, 0, id));
    let wanted = shares(only(&o.doc));
    let (content, back) = saved(&o);
    // The box has the size that the frame had on paper: 3 cm by 2 cm.
    assert!(content.contains(r#"svg:viewBox="0 0 3000"#), "{content}");
    assert_shares(&shares(only(&back)), &wanted);
}

/// **A change of the page's scale keeps the outline**: the box of no size counts on paper, so the save gives it the numbers it had on the paper it was read from.
#[test]
fn a_shape_keeps_its_outline_when_the_scale_of_its_page_changes() {
    for geometry in [of_drawingml("0 0 0 0", NAMED), of_drawingml("0 0 0 0", &path(FULL))] {
        let wanted = read_shares(&geometry, None);
        // The first file says 1 to 1: one with no settings has no place for a scale.
        for (from, to) in [(Some(1), 10.0), (Some(10), 1.0), (Some(10), 50.0), (Some(50), 10.0)] {
            let mut o = open(&drawing(&geometry, from));
            set_scale(&mut o.doc, to);
            let (content, back) = saved(&o);
            assert!(!content.contains(r#"svg:viewBox="0 0 0 0""#), "{from:?} to {to}: {content}");
            assert_shares(&shares(only(&back)), &wanted);
        }
    }
}
