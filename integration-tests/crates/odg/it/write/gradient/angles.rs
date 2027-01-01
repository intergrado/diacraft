//! A save over an `.odg` that an older program wrote, whose definitions say `draw:angle` with no unit, as tenths of a degree (`read/gradient/gradient_angles.rs`): the save
//! writes its own generator over that one, so the definitions that stay are given their unit. A drawing whose bare angles are degrees, or whose version is below 1.2, keeps its
//! definitions as they are.

use std::f64::consts::FRAC_PI_2;

use diacraft_doc::{CellName, Document};
use diacraft_odg::{OriginalPackage, WriteOptions, Written, write_with};

use crate::read::gradient::gradient_angles::{ANGLES, LIBREOFFICE_5, LIBREOFFICE_7, OPENOFFICE_ORG, angles_of, flat_squares, squares};
use crate::support::drawing::{Drawing, cell, num, shape};
use crate::write::plan::write_core::{Open, open, open_bytes, part, set_num, set_num_new, shape_mut};

fn save(o: &Open) -> Written {
    write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default())
        .unwrap_or_else(|e| panic!("the save is refused: {e}"))
}

/// The save of `o` after the first square has moved by a tenth of an inch, and the drawing it is read back as, which saves a second time with the same bytes.
fn moved(mut o: Open) -> (Written, Open) {
    let id = shape(&o.doc, 0, 0).id;
    let pin = num(cell(shape(&o.doc, 0, 0), "PinX"));
    set_num(shape_mut(&mut o.doc, 0, id), "PinX", pin + 0.1);
    let written = save(&o);
    let back = open_bytes(written.bytes.clone());
    assert_eq!(save(&back).bytes, written.bytes, "a save with no change of the saved file");
    (written, back)
}

/// The values of `draw:angle` in `xml`, in the order written.
fn angles_written(xml: &str) -> Vec<&str> {
    xml.split("draw:angle=\"").skip(1).filter_map(|rest| rest.split('"').next()).collect()
}

fn definition_angles(written: &Written) -> Vec<String> {
    angles_written(&part(&written.bytes, "styles.xml")).into_iter().map(str::to_owned).collect()
}

/// `d` with a see-through gradient of the bare angle `angle`, which a shape of the page shows.
fn with_opacity(d: Drawing, angle: &str) -> Drawing {
    d.common(&format!(r#"<draw:opacity draw:name="O" draw:style="linear" draw:start="0%" draw:end="100%" draw:angle="{angle}"/>"#))
        .auto(r##"<style:style style:name="o" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:fill="solid" draw:fill-color="#ff0000" draw:opacity-name="O"/></style:style>"##)
        .page(r#"<draw:rect draw:style-name="o" svg:width="2cm" svg:height="2cm" svg:x="1cm" svg:y="10cm"/>"#)
}

#[test]
fn a_save_over_an_older_program_gives_the_bare_angles_their_unit() {
    for generator in [LIBREOFFICE_5, OPENOFFICE_ORG] {
        let o = open(&squares("1.2", Some(generator), ANGLES));
        let before = angles_of(&o.doc);
        let (written, back) = moved(o);
        assert_eq!(definition_angles(&written), ["30deg", "30deg", "3deg", "30.0deg"], "{generator}");
        assert_eq!(angles_of(&back.doc), before, "{generator}");
        // The file keeps its version and names its new writer; nothing else of a definition is changed.
        let styles = part(&written.bytes, "styles.xml");
        assert!(styles.contains(r#"office:version="1.2""#), "{generator}");
        assert!(part(&written.bytes, "meta.xml").contains("<meta:generator>DiaCraft/"), "{generator}");
        for angle in ["30deg", "3deg", "30.0deg"] {
            assert!(styles.contains(&format!(r##"draw:end-color="#000000" draw:angle="{angle}"/>"##)), "{generator}: {angle}");
        }
        assert!(written.notes.is_empty(), "{:?}", written.notes);
    }
}

#[test]
fn a_see_through_gradient_gets_its_unit_too() {
    let (written, _) = moved(open(&with_opacity(squares("1.2", Some(LIBREOFFICE_5), ANGLES), "900")));
    assert_eq!(definition_angles(&written), ["30deg", "30deg", "3deg", "30.0deg", "90deg"]);
}

#[test]
fn a_drawing_whose_bare_angles_are_degrees_or_below_1_2_keeps_its_definitions() {
    for (version, generator) in [("1.2", LIBREOFFICE_7), ("1.3", LIBREOFFICE_5), ("1.1", OPENOFFICE_ORG)] {
        let o = open(&with_opacity(squares(version, Some(generator), ANGLES), "900"));
        let before = angles_of(&o.doc);
        let (written, back) = moved(o);
        assert_eq!(definition_angles(&written), ["300", "30deg", "30", "30.0deg", "900"], "{version} {generator}");
        assert_eq!(angles_of(&back.doc), before, "{version} {generator}");
    }
}

#[test]
fn a_save_with_no_change_keeps_the_bytes_of_an_older_program_s_file() {
    let o = open(&squares("1.2", Some(LIBREOFFICE_5), ANGLES));
    let written = save(&o);
    assert!(!written.edited);
    assert_eq!(written.bytes, o.bytes);
}

#[test]
fn a_shape_turned_after_the_open_keeps_its_gradient() {
    let mut o = open(&squares("1.2", Some(LIBREOFFICE_5), ANGLES));
    let before = angles_of(&o.doc);
    let id = shape(&o.doc, 0, 0).id;
    set_num_new(shape_mut(&mut o.doc, 0, id), "Angle", FRAC_PI_2);
    let written = save(&o);
    let back = open_bytes(written.bytes.clone());
    assert_eq!(angles_of(&back.doc), before);
    for name in ["content.xml", "styles.xml"] {
        let xml = part(&written.bytes, name);
        assert!(angles_written(&xml).iter().all(|angle| angle.ends_with("deg")), "{name}: {:?}", angles_written(&xml));
    }
}

#[test]
fn a_flat_drawing_of_an_older_program_gets_the_units() {
    let o = open_bytes(flat_squares("1.2", LIBREOFFICE_5, ANGLES));
    let before = angles_of(&o.doc);
    let (written, back) = moved(o);
    let xml = String::from_utf8(written.bytes).unwrap();
    assert_eq!(angles_written(&xml), ["30deg", "30deg", "3deg", "30.0deg"]);
    assert_eq!(angles_of(&back.doc), before);
}

#[test]
fn a_new_file_that_takes_the_definitions_along_says_the_units() {
    let o = open(&squares("1.2", Some(LIBREOFFICE_5), ANGLES));
    let written = write_with(&o.doc, None, &WriteOptions::default()).expect("a new file");
    let back = open_bytes(written.bytes.clone());
    assert_eq!(angles_of(&back.doc), angles_of(&o.doc));
    let xml = part(&written.bytes, "styles.xml");
    let angles = angles_written(&xml);
    assert!(angles.iter().all(|angle| angle.ends_with("deg")), "{angles:?}");
}

#[test]
fn the_model_holds_the_angle_in_degrees() {
    let doc: Document = open(&squares("1.2", Some(LIBREOFFICE_5), ANGLES)).doc;
    let held: Vec<String> = doc
        .ext
        .get()
        .into_iter()
        .flat_map(|data| data.odf.definitions.iter())
        .filter_map(|definition| definition.element.attrs.get("draw:angle").map(str::to_owned))
        .collect();
    assert_eq!(held, ["30deg", "30deg", "3deg", "30.0deg"]);
    assert!(shape(&doc, 0, 0).sheet.cells.contains_key(&CellName::new("FillGradientAngle")));
}
