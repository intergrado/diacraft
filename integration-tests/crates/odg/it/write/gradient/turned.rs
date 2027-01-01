//! A gradient of a shape that is turned or flipped, written into an `.odg` for another program, which turns none with its shape:
//! a gradient that turns with its shape is written turned, one that does not is laid out in the upright box round the turned shape, and the drawing opens again as it was.

use std::f64::consts::FRAC_PI_2;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Shape, Value};
use diacraft_odg::{OriginalPackage, WriteOptions, Written, write_with};

use crate::support::drawing::{Drawing, num, shape};
use crate::write::plan::write_core::{Open, open, open_bytes, part, shape_mut};

const GRADIENT: &str = r##"<draw:gradient draw:name="G" draw:style="linear" draw:start-color="#ff0000" draw:end-color="#0000ff"/>"##;

const CORNER: &str =
    r##"<draw:gradient draw:name="C" draw:style="radial" draw:cx="0%" draw:cy="0%" draw:start-color="#ff0000" draw:end-color="#0000ff"/>"##;

const OURS: &str = "DiaCraft_20_gradient_20_";

/// The graphic style `g` with a fill of the gradient `name`.
fn style(name: &str) -> String {
    format!(
        r#"<style:style style:name="g" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:fill="gradient" draw:fill-gradient-name="{name}"/></style:style>"#
    )
}

/// A rectangle of 4 by 2 cm with the style `g`, turned as `turn` says (none when empty).
fn rect(turn: &str) -> String {
    let place = if turn.is_empty() { r#"svg:x="4cm" svg:y="5cm""#.to_owned() } else { format!(r#"draw:transform="{turn} translate (6cm 10cm)""#) };
    format!(r#"<draw:rect draw:style-name="g" svg:width="4cm" svg:height="2cm" {place}/>"#)
}

fn opened(gradient: &str, name: &str, turn: &str) -> Open {
    open(&Drawing::a4().common(gradient).auto(&style(name)).page(&rect(turn)))
}

fn save(o: &Open) -> Written {
    write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default())
        .unwrap_or_else(|e| panic!("the save is refused: {e}"))
}

/// Saves, and opens the saved file again, which is saved a second time with the same bytes. Gives the file's content and styles beside it.
fn again(o: &Open) -> (String, Open) {
    let written = save(o);
    let parts = format!("{}{}", part(&written.bytes, "content.xml"), part(&written.bytes, "styles.xml"));
    let back = open_bytes(written.bytes.clone());
    assert_eq!(save(&back).bytes, written.bytes, "a save with no change of the saved file");
    (parts, back)
}

fn set(shape: &mut Shape, cell: &str, value: f64) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.cells.insert(CellName::new(cell), Cell::constant(Value::from_number(value).expect("a number")));
}

/// Sets a cell of the first shape of the page.
fn set_first(doc: &mut Document, cell: &str, value: f64) {
    let id = shape(doc, 0, 0).id;
    set(shape_mut(doc, 0, id), cell, value);
}

fn cell_of(doc: &Document, name: &str) -> Option<f64> {
    shape(doc, 0, 0).sheet.cells.get(&CellName::new(name)).map(|c| num(Some(c)))
}

/// Whether the file names a definition of ours that starts with `dir_and_angle`, as `0_20_900`.
fn names(parts: &str, dir_and_angle: &str) -> bool {
    parts.contains(&format!(r#"draw:fill-gradient-name="{OURS}{dir_and_angle}_20_"#))
}

#[test]
fn a_gradient_of_the_file_stays_the_file_s_when_its_shape_is_turned() {
    let mut o = opened(GRADIENT, "G", "");
    set_first(&mut o.doc, "Angle", FRAC_PI_2);
    let (parts, back) = again(&o);
    assert!(parts.contains(r#"draw:fill-gradient-name="G""#) && !parts.contains(OURS), "{parts}");
    assert_eq!(cell_of(&back.doc, "RotateGradientWithShape"), Some(0.0));
}

#[test]
fn a_gradient_that_turns_with_its_shape_is_written_turned() {
    let mut o = opened(GRADIENT, "G", "rotate (1.5707963267949)");
    set_first(&mut o.doc, "RotateGradientWithShape", 1.0);
    let (parts, back) = again(&o);
    // From the top to the bottom, turned by a quarter: from the left.
    assert!(names(&parts, "0_20_900"), "{parts}");
    assert_eq!(cell_of(&back.doc, "RotateGradientWithShape"), Some(1.0));
    let angle = cell_of(&back.doc, "FillGradientAngle").expect("the angle of its own");
    assert!((angle - FRAC_PI_2).abs() < 1e-6, "{angle}");
}

#[test]
fn between_the_quarter_turns_the_stops_move_toward_the_middle() {
    let mut o = opened(GRADIENT, "G", "rotate (0.523598775598299)");
    set_first(&mut o.doc, "RotateGradientWithShape", 1.0);
    let (parts, back) = again(&o);
    // The box round a shape of 4 by 2 cm turned by 30 degrees is 5.464 cm long from its top to its bottom, the shape 2: the colors run over the 2 in the middle.
    assert!(parts.contains(&format!(r#"draw:fill-gradient-name="{OURS}0_20_300_20_ff0000p317_20_0000ffp683""#)), "{parts}");
    let angle = cell_of(&back.doc, "FillGradientAngle").expect("the angle of its own");
    assert!((angle - FRAC_PI_2).abs() < 1e-6, "{angle}");
}

#[test]
fn a_turn_of_an_opened_shape_writes_its_gradient_anew() {
    let mut o = opened(GRADIENT, "G", "");
    set_first(&mut o.doc, "RotateGradientWithShape", 1.0);
    let (parts, mut back) = again(&o);
    assert!(!parts.contains(OURS), "an upright shape keeps the file's: {parts}");
    set_first(&mut back.doc, "Angle", FRAC_PI_2);
    let (parts, turned) = again(&back);
    assert!(names(&parts, "0_20_900"), "{parts}");
    assert_eq!(cell_of(&turned.doc, "RotateGradientWithShape"), Some(1.0));
}

#[test]
fn a_flip_along_the_gradient_turns_it_round() {
    let mut o = opened(GRADIENT, "G", "");
    set_first(&mut o.doc, "RotateGradientWithShape", 1.0);
    set_first(&mut o.doc, "FlipY", 1.0);
    let (parts, _) = again(&o);
    assert!(names(&parts, "0_20_1800"), "{parts}");
}

#[test]
fn a_corner_of_a_radial_gradient_goes_to_the_next_at_a_quarter_turn() {
    let mut o = opened(CORNER, "C", "");
    set_first(&mut o.doc, "RotateGradientWithShape", 1.0);
    set_first(&mut o.doc, "Angle", FRAC_PI_2);
    let (parts, _) = again(&o);
    // The corner at the top left is the one at the bottom left after it.
    assert!(names(&parts, "2_20_0"), "{parts}");
}

#[test]
fn a_gradient_that_does_not_turn_is_laid_out_in_the_box_round_the_turned_shape() {
    let mut o = opened(GRADIENT, "G", "");
    set_first(&mut o.doc, "FillGradientAngle", std::f64::consts::FRAC_PI_4);
    set_first(&mut o.doc, "Angle", FRAC_PI_2);
    let (parts, _) = again(&o);
    // The box round the turned shape is 2 cm wide and 4 cm high, not 4 by 2: the bands of 45 degrees lie for that box.
    assert!(names(&parts, "0_20_634"), "{parts}");
}

#[test]
fn an_old_file_of_ours_with_a_turned_gradient_opens_as_it_did() {
    let ours = format!(
        r##"<draw:gradient draw:name="{OURS}0_20_900_20_ff0000p0_20_0000ffp1000" draw:style="linear" draw:start-color="#ff0000" draw:end-color="#0000ff" draw:angle="90deg"/>"##
    );
    let o = opened(&ours, &format!("{OURS}0_20_900_20_ff0000p0_20_0000ffp1000"), "rotate (1.5707963267949)");
    assert_eq!(cell_of(&o.doc, "RotateGradientWithShape"), None);
    assert_eq!(save(&o).bytes, o.bytes);
}

#[test]
fn a_turned_group_turns_the_gradients_of_its_members() {
    let body =
        format!("<draw:g>{}{}</draw:g>", rect(""), r#"<draw:rect draw:style-name="g" svg:x="4cm" svg:y="9cm" svg:width="4cm" svg:height="2cm"/>"#);
    let mut o = open(&Drawing::a4().common(GRADIENT).auto(&style("G")).page(&body));
    let id = shape(&o.doc, 0, 0).id;
    let group = shape_mut(&mut o.doc, 0, id);
    for member in 0..2 {
        set(Arc::make_mut(group.children.get_mut(member).expect("a member")), "RotateGradientWithShape", 1.0);
    }
    set(group, "Angle", FRAC_PI_2);
    let (parts, _) = again(&o);
    // Both members name the turned definition, and none an upright one.
    assert!(names(&parts, "0_20_900") && !names(&parts, "0_20_0"), "{parts}");
}
