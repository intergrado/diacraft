//! A hatch of another program opens as the DiaCraft pattern nearest to it: by its kind (single, double, triple), then its direction (to 0, 45, 90 or 135 degrees), then its spacing by ratio.
//! `FillForegnd` is the colour of its lines and `FillBkgnd` the ground, which is clear (`FillBkgndTrans` 1) where the file draws none.

use diacraft_doc::Shape;

use crate::support::drawing::{Drawing, cell, num, shape, text};

/// The `draw:hatch` definitions of the drawing, in `office:styles`.
fn hatch(name: &str, style: &str, colour: &str, distance: &str, rotation: &str) -> String {
    format!(r#"<draw:hatch draw:name="{name}" draw:style="{style}" draw:color="{colour}" draw:distance="{distance}" draw:rotation="{rotation}"/>"#)
}

/// An automatic graphic style that fills with the hatch `name`, with `more` graphic properties.
fn style(style: &str, name: &str, more: &str) -> String {
    format!(
        r#"<style:style style:name="{style}" style:family="graphic"><style:graphic-properties draw:fill="hatch" draw:fill-hatch-name="{name}" {more}/></style:style>"#
    )
}

fn rect(style: &str) -> String {
    format!(r#"<draw:rect draw:style-name="{style}" svg:width="4cm" svg:height="4cm" svg:x="1cm" svg:y="1cm"/>"#)
}

fn pattern(s: &Shape) -> f64 {
    num(cell(s, "FillPattern"))
}

#[test]
fn a_hatched_box_of_another_program_takes_the_nearest_pattern() {
    let common = [hatch("H1", "single", "#000000", "0.1cm", "900"), hatch("H2", "double", "#c00000", "0.2cm", "450")].concat();
    let auto =
        [style("gr1", "H1", ""), style("gr2", "H2", ""), style("gr3", "H2", r##"draw:fill-color="#ffff00" draw:fill-hatch-solid="true""##)].concat();
    let body = [rect("gr1"), rect("gr2"), rect("gr3")].concat();
    let (doc, _) = Drawing::a4().common(&common).auto(&auto).page(&body).read();

    let (a, b, c) = (shape(&doc, 0, 0), shape(&doc, 0, 1), shape(&doc, 0, 2));
    // Single lines upright, 0.1 cm apart: the thin upright pattern.
    assert_eq!((pattern(a), text(cell(a, "FillForegnd"))), (20.0, "#000000"));
    assert_eq!(num(cell(a, "FillBkgndTrans")), 1.0);
    // Double lines at 45 degrees.
    assert_eq!((pattern(b), text(cell(b, "FillForegnd"))), (4.0, "#C00000"));
    assert_eq!(num(cell(b, "FillBkgndTrans")), 1.0);
    // Over a ground: the ground is the fill colour.
    assert_eq!((pattern(c), text(cell(c, "FillForegnd")), text(cell(c, "FillBkgnd"))), (4.0, "#C00000", "#FFFF00"));
    assert!(cell(c, "FillBkgndTrans").is_none_or(|t| num(Some(t)) == 0.0));
}

#[test]
fn the_kind_the_direction_and_the_spacing_pick_the_pattern() {
    // (kind, rotation, distance, pattern)
    let rows: [(&str, &str, &str, f64); 13] = [
        ("single", "0", "0.2cm", 6.0),
        ("single", "0", "0.05cm", 19.0),
        ("single", "30deg", "0.15cm", 2.0),
        ("single", "450", "0.05cm", 22.0),
        ("single", "1350", "0.2cm", 5.0),
        ("single", "1350", "0.05cm", 21.0),
        ("single", "2700", "0.2cm", 7.0),
        ("single", "1800", "0.2cm", 6.0),
        ("double", "0", "0.05cm", 23.0),
        ("double", "900", "0.2cm", 3.0),
        ("double", "1350", "0.2cm", 4.0),
        ("triple", "0", "0.2cm", 3.0),
        ("triple", "450", "0.2cm", 4.0),
    ];
    let common: String = rows.iter().enumerate().map(|(i, (k, r, d, _))| hatch(&format!("H{i}"), k, "#123456", d, r)).collect();
    let auto: String = (0..rows.len()).map(|i| style(&format!("gr{i}"), &format!("H{i}"), "")).collect();
    let body: String = (0..rows.len()).map(|i| rect(&format!("gr{i}"))).collect();
    let (doc, _) = Drawing::a4().common(&common).auto(&auto).page(&body).read();
    for (i, (kind, rotation, distance, expected)) in rows.iter().enumerate() {
        assert_eq!(pattern(shape(&doc, 0, i)), *expected, "{kind} {rotation} {distance}");
    }
}

#[test]
fn a_hatch_of_numbers_no_drawing_has_still_picks_a_pattern() {
    let odd = [("0cm", "0"), ("-1cm", "450"), ("1e300cm", "1e308"), ("abc", "xyz"), ("1cm", "-900")];
    let common: String = odd.iter().enumerate().map(|(i, (d, r))| hatch(&format!("H{i}"), "single", "#000000", d, r)).collect();
    let auto: String = (0..odd.len()).map(|i| style(&format!("gr{i}"), &format!("H{i}"), "")).collect();
    let body: String = (0..odd.len()).map(|i| rect(&format!("gr{i}"))).collect();
    let (doc, _) = Drawing::a4().common(&common).auto(&auto).page(&body).read();
    for i in 0..odd.len() {
        let p = pattern(shape(&doc, 0, i));
        assert!([2.0, 5.0, 6.0, 7.0, 13.0, 14.0, 15.0, 16.0, 19.0, 20.0, 21.0, 22.0].contains(&p), "{p}");
    }
}

#[test]
fn a_fill_whose_hatch_the_drawing_lacks_opens_as_before() {
    let auto = [style("gr1", "Missing", ""), style("gr2", "Missing", r##"draw:fill-color="#ffff00" draw:fill-hatch-solid="true""##)].concat();
    let (doc, _) = Drawing::a4().auto(&auto).page(&[rect("gr1"), rect("gr2")].concat()).read();
    assert_eq!(pattern(shape(&doc, 0, 0)), 0.0);
    assert_eq!((pattern(shape(&doc, 0, 1)), text(cell(shape(&doc, 0, 1), "FillForegnd"))), (1.0, "#FFFF00"));
}

#[test]
fn the_opacity_of_a_hatch_fills_its_lines_and_its_ground() {
    let common = hatch("H", "single", "#000000", "0.2cm", "0");
    let auto = [
        style("gr1", "H", r#"draw:opacity="50%""#),
        style("gr2", "H", r##"draw:opacity="50%" draw:fill-color="#ffff00" draw:fill-hatch-solid="true""##),
    ]
    .concat();
    let (doc, _) = Drawing::a4().common(&common).auto(&auto).page(&[rect("gr1"), rect("gr2")].concat()).read();
    let trans = |at, name| num(cell(shape(&doc, 0, at), name));
    assert_eq!((trans(0, "FillForegndTrans"), trans(0, "FillBkgndTrans")), (0.5, 1.0));
    assert_eq!((trans(1, "FillForegndTrans"), trans(1, "FillBkgndTrans")), (0.5, 0.5));
}

#[test]
fn a_solid_fill_over_a_hatched_style_keeps_the_fill_color() {
    let common = [
        hatch("H", "single", "#000000", "0.2cm", "0"),
        r##"<style:style style:name="Hatched" style:family="graphic"><style:graphic-properties draw:fill="hatch" draw:fill-hatch-name="H" draw:fill-color="#00ff00"/></style:style>"##.to_owned(),
    ]
    .concat();
    let auto = r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="Hatched"><style:graphic-properties draw:fill="solid"/></style:style>"#;
    let (doc, _) = Drawing::a4().common(&common).auto(auto).page(&rect("gr1")).read();
    let s = shape(&doc, 0, 0);
    assert_eq!((pattern(s), text(cell(s, "FillForegnd"))), (1.0, "#00FF00"));
}
