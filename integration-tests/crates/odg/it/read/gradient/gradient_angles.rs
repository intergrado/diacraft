//! The unit of a `draw:angle` that has none, read from an `.odg`: a file below ODF 1.2, or of 1.2 by an older program, writes it in tenths of a degree, and any other in
//! degrees. An angle with a unit is what it says. Every drawing here is written by hand.

use diacraft_doc::Document;

use crate::support::build::{DRAWING, package};
use crate::support::drawing::{Drawing, cell, meta, num, shape};

/// The four angles of each case: two bare, two with a unit.
pub(crate) const ANGLES: [&str; 4] = ["300", "30deg", "30", "30.0deg"];

/// What [`ANGLES`] mean where a bare number is tenths of a degree.
const TENTHS: [&str; 4] = ["30deg", "30deg", "3deg", "30deg"];

/// What [`ANGLES`] mean where a bare number is degrees.
const DEGREES: [&str; 4] = ["300deg", "30deg", "30deg", "30deg"];

pub(crate) const LIBREOFFICE_5: &str = "LibreOffice/5.0.3.2$Windows_x86 LibreOffice_project/x";
pub(crate) const LIBREOFFICE_7: &str = "LibreOffice/7.0.4.2$Linux_X86_64 LibreOffice_project/x";
pub(crate) const OPENOFFICE_ORG: &str = "OpenOffice.org/3.2$Win32 OpenOffice.org_project/320m12$Build-9483";

/// Four squares with a linear gradient each, `G0` to `G3`, of `angles`, in a drawing of `version` that `generator` wrote.
pub(crate) fn squares(version: &str, generator: Option<&str>, angles: [&str; 4]) -> Drawing {
    let mut d = Drawing::a4();
    d.version = version.to_owned();
    d.meta = generator.map(meta);
    let mut body = String::new();
    for (i, angle) in angles.iter().enumerate() {
        d = d.common(&format!(
            r##"<draw:gradient draw:name="G{i}" draw:style="linear" draw:start-color="#ffffff" draw:end-color="#000000" draw:angle="{angle}"/>"##
        ));
        d = d.auto(&format!(
            r#"<style:style style:name="g{i}" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:fill="gradient" draw:fill-gradient-name="G{i}"/></style:style>"#
        ));
        let x = 1 + 5 * i;
        body.push_str(&format!(r#"<draw:rect draw:style-name="g{i}" svg:width="4cm" svg:height="4cm" svg:x="{x}cm" svg:y="1cm"/>"#));
    }
    d.page(&body)
}

/// A flat drawing of the same four squares.
pub(crate) fn flat_squares(version: &str, generator: &str, angles: [&str; 4]) -> Vec<u8> {
    let d = squares(version, None, angles);
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document {} office:version=\"{version}\" office:mimetype=\"application/vnd.oasis.opendocument.graphics\"><office:meta><meta:generator>{generator}</meta:generator></office:meta><office:styles>{}</office:styles><office:automatic-styles>{}{}</office:automatic-styles><office:master-styles>{}</office:master-styles><office:body><office:drawing>{}</office:drawing></office:body></office:document>",
        d.ns, d.common, d.styles_auto, d.auto, d.masters, d.pages
    )
    .into_bytes()
}

/// The `FillGradientAngle` of each of the four squares of `doc`.
pub(crate) fn angles_of(doc: &Document) -> [f64; 4] {
    std::array::from_fn(|at| num(cell(shape(doc, 0, at), "FillGradientAngle")))
}

/// The same in degrees, as the specs' vector says them: 90 degrees less the `draw:angle`, from 0 up to a whole turn.
fn degrees_of(doc: &Document) -> [f64; 4] {
    angles_of(doc).map(|angle| (angle.to_degrees() * 1000.0).round() / 1000.0)
}

/// The angles that a file of this program gives for `angles` with a unit.
fn said(angles: [&str; 4]) -> [f64; 4] {
    angles_of(&squares("1.3", Some("AnotherProgram/1.0"), angles).read().0)
}

fn read(bytes: &[u8]) -> Document {
    diacraft_odg::read(bytes, &diacraft_odg::Limits::default()).unwrap_or_else(|e| panic!("the drawing did not read: {e}")).0
}

#[test]
fn the_angles_of_the_measured_files() {
    assert_ne!(said(TENTHS), said(DEGREES));
    for (version, generator, expected) in [("1.2", LIBREOFFICE_5, [60.0, 60.0, 87.0, 60.0]), ("1.2", LIBREOFFICE_7, [150.0, 60.0, 60.0, 60.0])] {
        assert_eq!(degrees_of(&squares(version, Some(generator), ANGLES).read().0), expected, "{version} {generator}");
    }
    for (case, version, generator, means) in [
        ("v0", "1.2", LIBREOFFICE_5, TENTHS),
        ("v1", "1.2", "LibreOffice/6.0.6.2$Linux_X86_64 LibreOffice_project/x", TENTHS),
        ("v2", "1.2", OPENOFFICE_ORG, TENTHS),
        ("v3", "1.2", LIBREOFFICE_7, DEGREES),
        ("v4", "1.3", "LibreOffice/7.4.7.2$Linux_X86_64 LibreOffice_project/x", DEGREES),
        ("v5", "1.4", "LibreOffice/26.8.4.1$Linux_X86_64 LibreOffice_project/x", DEGREES),
        ("v6", "1.2", "AnotherProgram/1.0", DEGREES),
        ("v7", "1.1", "OpenOffice.org/2.4$Linux", TENTHS),
    ] {
        let package = squares(version, Some(generator), ANGLES).read().0;
        assert_eq!(angles_of(&package), said(means), "{case}");
        assert_eq!(angles_of(&read(&flat_squares(version, generator, ANGLES))), said(means), "{case}, flat");
    }
}

#[test]
fn the_angles_of_files_that_were_not_measured() {
    for (case, version, generator, means) in [
        ("Apache OpenOffice", "1.2", Some("OpenOffice/4.1.3$Unix OpenOffice.org_project/413m1$Build-9783"), TENTHS),
        ("a name that only begins as LibreOffice", "1.2", Some("LibreOfficeDev/5.0.0.0$Linux_X86_64 LibreOfficeDev_project/x"), DEGREES),
        ("DiaCraft", "1.2", Some("DiaCraft/0.3.0"), DEGREES),
        ("a number of two digits", "1.2", Some("LibreOffice/24.8.1.2$Linux_X86_64 LibreOffice_project/x"), DEGREES),
        ("no generator", "1.2", None, DEGREES),
        ("another version below 1.2", "1.0", Some(LIBREOFFICE_7), TENTHS),
        ("another version above 1.2", "1.3", Some(LIBREOFFICE_5), DEGREES),
    ] {
        let doc = squares(version, generator, ANGLES).read().0;
        assert_eq!(angles_of(&doc), said(means), "{case}");
    }
    // A missing version is below 1.2: neither part says one.
    let files = squares("1.3", Some("AnotherProgram/1.0"), ANGLES)
        .files()
        .into_iter()
        .map(|(name, bytes)| (name, String::from_utf8(bytes).unwrap().replace(r#" office:version="1.3">"#, ">").into_bytes()))
        .collect();
    assert_eq!(angles_of(&read(&package(DRAWING, files))), said(TENTHS), "no version");
}

#[test]
fn a_hatch_is_in_tenths_in_every_file() {
    let hatched = |version: &str, generator: &str| {
        let mut d = Drawing::a4()
            .common(r##"<draw:hatch draw:name="H" draw:style="single" draw:color="#000000" draw:distance="0.2cm" draw:rotation="450"/>"##)
            .auto(r#"<style:style style:name="h" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:fill="hatch" draw:fill-hatch-name="H"/></style:style>"#)
            .page(r#"<draw:rect draw:style-name="h" svg:width="4cm" svg:height="4cm" svg:x="1cm" svg:y="1cm"/>"#);
        d.version = version.to_owned();
        d.meta = Some(meta(generator));
        d.read().0
    };
    let new = hatched("1.3", "AnotherProgram/1.0");
    for (version, generator) in [("1.1", OPENOFFICE_ORG), ("1.2", LIBREOFFICE_5), ("1.2", LIBREOFFICE_7)] {
        assert_eq!(shape(&hatched(version, generator), 0, 0).sheet, shape(&new, 0, 0).sheet, "{version} {generator}");
    }
}

#[test]
fn an_angle_with_a_unit_is_what_it_says_in_an_old_file_too() {
    // 100 grad and 1 radian are 90 and 57.3 degrees; the bare number is -30 degrees.
    let doc = squares("1.2", Some(LIBREOFFICE_5), ["100grad", "1rad", "-300", "90deg"]).read().0;
    assert_eq!(degrees_of(&doc), [0.0, 32.704, 120.0, 0.0]);
}
