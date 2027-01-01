//! A view box of no size beside a stated sub-view size (`drawooo:sub-view-size`). The path counts in the stated size; the text area and the glue points count in the frame's hundredths of a millimetre.

use diacraft_doc::{CellAddr, Document, RowKey, SectionKey};
use diacraft_testkit::edited_file::EditedFile;
use serde_json::json;

use crate::support::drawing::{Drawing, cell, cell_at, close, cm, formula, num, only, row_cell};

/// The prefix of LibreOffice's pre-standard drawing namespace.
const DRAWOOO: &str = r#"xmlns:drawooo="http://openoffice.org/2010/draw""#;

/// A quarter of the frame's path in a view box of 21600 by 21600.
const QUARTER: &str = r#"draw:enhanced-path="M 0 0 L 5400 0 5400 10800 0 10800 Z N""#;

/// The public files name the frame's width and height through equations in the text area.
const WHOLE: &str = r#"<draw:equation draw:name="w" draw:formula="logwidth"/><draw:equation draw:name="h" draw:formula="logheight"/>"#;

/// A custom shape of 8 cm by 4 cm with `attributes` and `children` in its geometry.
fn shape_of(attributes: &str, children: &str) -> Drawing {
    Drawing::a4().page(&format!(
        r#"<draw:custom-shape svg:width="8cm" svg:height="4cm"><draw:enhanced-geometry {DRAWOOO} {attributes}>{children}</draw:enhanced-geometry></draw:custom-shape>"#
    ))
}

/// The geometry of a shape with `attributes` alone.
fn of(attributes: &str) -> Drawing {
    shape_of(attributes, "")
}

/// The outline of the only shape of `doc`, as rows.
fn outline(doc: &Document) -> diacraft_doc::Section {
    only(doc).sheet.section(&SectionKey::new("Geometry", Some(0))).expect("a geometry").as_ref().clone()
}

/// The value of an equation named `name` of the only shape of `doc`.
fn equation(doc: &Document, name: &str) -> f64 {
    num(cell_at(&only(doc).sheet, &CellAddr::in_row("User", None, RowKey::name(name), "Value")))
}

#[test]
fn a_sub_view_size_gives_the_path_the_same_rows_as_a_view_box_with_that_size() {
    let with_size = of(&format!(r#"svg:viewBox="0 0 21600 21600" draw:type="ooxml-non-primitive" {QUARTER}"#)).read().0;
    let with_sub = of(&format!(r#"svg:viewBox="0 0 0 0" draw:type="ooxml-non-primitive" drawooo:sub-view-size="21600 21600" {QUARTER}"#)).read().0;
    assert_eq!(outline(&with_sub), outline(&with_size));
    let s = only(&with_sub);
    close(num(row_cell(s, "Geometry", Some(0), 2, "X")), cm(2.0));
    close(num(row_cell(s, "Geometry", Some(0), 2, "Y")), cm(4.0));
    close(num(row_cell(s, "Geometry", Some(0), 3, "X")), cm(2.0));
    close(num(row_cell(s, "Geometry", Some(0), 3, "Y")), cm(2.0));
}

#[test]
fn the_text_area_and_the_glue_point_count_in_hundredths_of_the_frame() {
    let doc = of(
        r#"svg:viewBox="0 0 0 0" draw:type="ooxml-non-primitive" drawooo:sub-view-size="21600 21600" draw:text-areas="2000 0 logwidth 4000" draw:glue-points="2000 1000" draw:enhanced-path="M 0 0 L 21600 0 N""#,
    )
    .read()
    .0;
    let s = only(&doc);
    close(num(cell(s, "TxtWidth")), cm(6.0));
    close(num(cell(s, "TxtHeight")), cm(4.0));
    close(num(cell(s, "TxtPinX")), cm(5.0));
    close(num(cell(s, "TxtPinY")), cm(2.0));
    close(num(row_cell(s, "Connection", None, 4, "X")), cm(2.0));
    close(num(row_cell(s, "Connection", None, 4, "Y")), cm(3.0));
}

#[test]
fn logwidth_in_the_path_is_in_hundredths_of_the_frame_and_in_places_the_whole_width() {
    let doc = of(
        r#"svg:viewBox="0 0 0 0" draw:type="ooxml-non-primitive" drawooo:sub-view-size="21600 21600" draw:text-areas="0 0 logwidth logheight" draw:glue-points="logwidth logheight" draw:enhanced-path="M 0 0 L logwidth 0 N""#,
    )
    .read()
    .0;
    let s = only(&doc);
    close(num(row_cell(s, "Geometry", Some(0), 2, "X")), cm(8.0) * 8000.0 / 21600.0);
    let f = formula(row_cell(s, "Geometry", Some(0), 2, "X")).unwrap_or("");
    assert!(f.contains("2540") && f.contains("21600"), "{f}");
    close(num(cell(s, "TxtWidth")), cm(8.0));
    close(num(cell(s, "TxtHeight")), cm(4.0));
    close(num(cell(s, "TxtPinX")), cm(4.0));
    close(num(cell(s, "TxtPinY")), cm(2.0));
    close(num(row_cell(s, "Connection", None, 4, "X")), cm(8.0));
    close(num(row_cell(s, "Connection", None, 4, "Y")), 0.0);
}

#[test]
fn equal_sub_view_pairs_count_and_differing_ones_leave_the_frame() {
    let base = format!(r#"svg:viewBox="0 0 0 0" draw:type="ooxml-non-primitive" {QUARTER}"#);
    let equal = of(&format!(r#"{base} drawooo:sub-view-size="21600 21600 21600 21600""#)).read().0;
    let single = of(&format!(r#"{base} drawooo:sub-view-size="21600 21600""#)).read().0;
    assert_eq!(outline(&equal), outline(&single));
    let differs = of(&format!(r#"{base} drawooo:sub-view-size="21600 21600 10800 10800""#)).read().0;
    let none = of(&base).read().0;
    assert_eq!(outline(&differs), outline(&none));
    assert_ne!(outline(&differs), outline(&single));
    close(num(row_cell(only(&differs), "Geometry", Some(0), 2, "X")), cm(5.4));
    let other = of(
        r#"svg:viewBox="0 0 0 0" draw:type="ooxml-non-primitive" draw:enhanced-path="M 0 0 L 5400 2000 N" drawooo:sub-view-size="10800 5400 10800 5400""#,
    )
    .read()
    .0;
    let mirror = of(r#"svg:viewBox="0 0 10800 5400" draw:type="ooxml-non-primitive" draw:enhanced-path="M 0 0 L 5400 2000 N""#).read().0;
    assert_eq!(outline(&other), outline(&mirror));
}

#[test]
fn a_sub_view_size_needs_whole_numbers_above_zero_with_one_blank() {
    let base = r#"svg:viewBox="0 0 0 0" draw:type="ooxml-non-primitive" draw:enhanced-path="M 0 0 L 5400 2000 N""#;
    let none = of(base).read().0;
    let width_only = of(&format!(r#"{base} drawooo:sub-view-size="21600""#)).read().0;
    let with_box = of(r#"svg:viewBox="0 0 21600 4000" draw:type="ooxml-non-primitive" draw:enhanced-path="M 0 0 L 5400 2000 N""#).read().0;
    assert_eq!(outline(&width_only), outline(&with_box));
    for bad in ["21600.0 21600", "21600,21600", " 21600 21600", "21600 21600 ", "21600  21600", "word 21600", "0 21600", "-21600 21600", ""] {
        let doc = of(&format!(r#"{base} drawooo:sub-view-size="{bad}""#)).read().0;
        assert_eq!(outline(&doc), outline(&none), "{bad:?}");
    }
}

#[test]
fn a_view_box_of_its_own_size_and_another_type_stay_as_they_were() {
    let path = r#"draw:enhanced-path="M 0 0 L 5400 2000 N""#;
    let plain = of(&format!(r#"svg:viewBox="0 0 21600 21600" draw:type="ooxml-non-primitive" {path}"#)).read().0;
    let said = of(&format!(r#"svg:viewBox="0 0 21600 21600" draw:type="ooxml-non-primitive" drawooo:sub-view-size="10800 10800" {path}"#)).read().0;
    assert_eq!(outline(&said), outline(&plain));
    close(num(row_cell(only(&said), "Geometry", Some(0), 2, "X")), cm(2.0));
    let other = of(&format!(r#"svg:viewBox="0 0 0 0" draw:type="non-primitive" drawooo:sub-view-size="21600 21600" {path}"#)).read().0;
    let other_none = of(&format!(r#"svg:viewBox="0 0 0 0" draw:type="non-primitive" {path}"#)).read().0;
    assert_eq!(outline(&other), outline(&other_none));
}

#[test]
fn equations_follow_the_box_of_the_place_that_uses_them_and_a_shared_one_follows_the_path() {
    let equations = r#"<draw:equation draw:name="f0" draw:formula="width/2"/>"#;
    let path_only = shape_of(
        r#"svg:viewBox="0 0 0 0" draw:type="ooxml-non-primitive" drawooo:sub-view-size="21600 21600" draw:enhanced-path="M 0 0 L ?f0 0 N""#,
        equations,
    )
    .read()
    .0;
    close(equation(&path_only, "ODFEq0"), 10800.0);
    close(num(row_cell(only(&path_only), "Geometry", Some(0), 2, "X")), cm(4.0));
    let text_only = shape_of(
        r#"svg:viewBox="0 0 0 0" draw:type="ooxml-non-primitive" drawooo:sub-view-size="21600 21600" draw:text-areas="?f0 0 logwidth logheight" draw:enhanced-path="M 0 0 L 21600 0 N""#,
        equations,
    )
    .read()
    .0;
    close(equation(&text_only, "ODFEq0"), 4000.0);
    close(num(cell(only(&text_only), "TxtWidth")), cm(4.0));
    close(num(cell(only(&text_only), "TxtPinX")), cm(6.0));
    let shared = shape_of(
        r#"svg:viewBox="0 0 0 0" draw:type="ooxml-non-primitive" drawooo:sub-view-size="21600 21600" draw:text-areas="0 0 ?f0 logheight" draw:enhanced-path="M 0 0 L ?f0 0 N""#,
        equations,
    )
    .read()
    .0;
    close(equation(&shared, "ODFEq0"), 10800.0);
    close(num(row_cell(only(&shared), "Geometry", Some(0), 2, "X")), cm(4.0));
    close(num(cell(only(&shared), "TxtWidth")), cm(4.0));
}

/// The shape with `sub_view` on its geometry.
fn framed_by_equations(sub_view: &str) -> Drawing {
    shape_of(
        &format!(
            r#"svg:viewBox="0 0 0 0" draw:type="ooxml-non-primitive" {sub_view} draw:text-areas="2000 0 ?w ?h" draw:glue-points="2000 1000" draw:enhanced-path="M 5400 5400 L 21600 5400 21600 21600 5400 21600 Z N""#
        ),
        WHOLE,
    )
}

/// The places of the second and third rows of the outline of `drawing`, in centimetres from the left and the bottom.
fn corners(drawing: &Drawing) -> [(f64, f64); 2] {
    let doc = drawing.read().0;
    let s = only(&doc);
    [2, 4].map(|row| (num(row_cell(s, "Geometry", Some(0), row, "X")) / cm(1.0), num(row_cell(s, "Geometry", Some(0), row, "Y")) / cm(1.0)))
}

#[test]
fn an_equation_of_logwidth_in_the_text_area_is_the_whole_width_of_the_frame() {
    let drawing = framed_by_equations(r#"drawooo:sub-view-size="21600 21600""#);
    let got = corners(&drawing);
    close(got[0].0, 8.0);
    close(got[0].1, 3.0);
    close(got[1].0, 2.0);
    close(got[1].1, 0.0);
    let doc = drawing.read().0;
    let s = only(&doc);
    close(num(cell(s, "TxtWidth")), cm(6.0));
    close(num(cell(s, "TxtHeight")), cm(4.0));
    close(num(cell(s, "TxtPinX")), cm(5.0));
    close(num(cell(s, "TxtPinY")), cm(2.0));
    close(num(row_cell(s, "Connection", None, 4, "X")), cm(2.0));
    close(num(row_cell(s, "Connection", None, 4, "Y")), cm(3.0));
}

#[test]
fn a_wider_stated_size_brings_the_path_in_and_a_missing_one_leaves_it_in_the_frame() {
    let got = corners(&framed_by_equations(r#"drawooo:sub-view-size="43200 21600""#));
    close(got[0].0, 4.0);
    close(got[1].0, 1.0);
    let got = corners(&framed_by_equations(""));
    close(got[0].0, 21.6);
    close(got[1].0, 5.4);
}

#[test]
fn an_equation_the_path_and_a_glue_point_both_use_is_read_in_the_places_box_too() {
    let doc = shape_of(
        r#"svg:viewBox="0 0 0 0" draw:type="ooxml-non-primitive" drawooo:sub-view-size="21600 21600" draw:glue-points="?edge 0" draw:enhanced-path="M 0 0 L ?edge 0 N""#,
        r#"<draw:equation draw:name="edge" draw:formula="width"/>"#,
    )
    .read()
    .0;
    let s = only(&doc);
    close(equation(&doc, "ODFEq0"), 21600.0);
    close(num(row_cell(s, "Connection", None, 4, "X")), cm(8.0));
    close(num(row_cell(s, "Connection", None, 4, "Y")), cm(4.0));
}

/// The shape of the pair of boxes with equations in both: `f0` and `f2` in the path, `f1` and `f3` only in the text area.
fn two_box_equations() -> Drawing {
    Drawing::a4().page(
        r#"<draw:custom-shape svg:width="6cm" svg:height="4cm"><text:p>w</text:p><draw:enhanced-geometry xmlns:drawooo="http://openoffice.org/2010/draw" svg:viewBox="0 0 0 0" drawooo:sub-view-size="100 100" draw:type="ooxml-non-primitive" draw:enhanced-path="M 0 0 L ?f2 0 ?f0 100 0 100 Z N" draw:text-areas="0 0 ?f1 ?f3"><draw:equation draw:name="f0" draw:formula="logwidth"/><draw:equation draw:name="f1" draw:formula="?f0 +1"/><draw:equation draw:name="f2" draw:formula="width"/><draw:equation draw:name="f3" draw:formula="?f2 +1"/></draw:enhanced-geometry></draw:custom-shape>"#,
    )
}

#[test]
fn the_text_block_of_a_two_box_shape_grows_with_the_shape() {
    let drawing = two_box_equations();
    let mut file = EditedFile::open(&drawing.bytes(), "odg").unwrap();
    let s = only(file.document().unwrap());
    close(num(cell(s, "TxtHeight")), cm(6.001));
    let id = s.id;
    file.run("shape.resize", &json!({"id": id, "x": 0.0, "y": 0.0, "width": 7.5 / 2.54, "height": 5.0 / 2.54})).unwrap();
    let s = only(file.document().unwrap());
    close(num(cell(s, "TxtHeight")), cm(5.0 * 6001.0 / 4000.0));
}
