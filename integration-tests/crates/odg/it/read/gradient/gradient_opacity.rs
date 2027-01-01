//! `draw:opacity` beside a gradient: one attribute says the share of the whole fill, so every stop of the gradient has the transparency
//! `1 - p`, and `FillForegndTrans` stays the share of a fill of one color. The opacity counts wherever it stands: on the shape's own style, on a parent style or on the
//! default style. A drawing with no opacity, or with one of 100%, gains no cell. Every drawing here is written by hand.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, ShapeRef, SheetRef};

use crate::support::drawing::{Drawing, cell, num, shape};

const GRADIENT: &str = r##"<draw:gradient draw:name="G" draw:style="linear" draw:start-color="#ff0000" draw:end-color="#0000ff"/>"##;

const THREE: &str = r##"<draw:gradient xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0" draw:name="T" draw:style="linear"><loext:gradient-stop svg:offset="0" loext:color-type="rgb" loext:color-value="#ff0000"/><loext:gradient-stop svg:offset="0.5" loext:color-type="rgb" loext:color-value="#00ff00"/><loext:gradient-stop svg:offset="1" loext:color-type="rgb" loext:color-value="#0000ff"/></draw:gradient>"##;

const FILL: &str = r#"draw:fill="gradient" draw:fill-gradient-name="G""#;

/// A common style `name` under `parent` (none when empty) with the graphic properties `props`.
fn common(name: &str, parent: &str, props: &str) -> String {
    let parent = if parent.is_empty() { String::new() } else { format!(r#" style:parent-style-name="{parent}""#) };
    format!(r#"<style:style style:name="{name}"{parent} style:family="graphic"><style:graphic-properties {props}/></style:style>"#)
}

/// A drawing whose shapes are one rectangle for each of `shapes`, each on an automatic style of a parent and graphic properties, with `styles` in `office:styles`.
fn drawing(styles: &str, shapes: &[(&str, &str)]) -> Drawing {
    let mut d = Drawing::a4().common(&format!("{GRADIENT}{THREE}{styles}"));
    let mut body = String::new();
    for (i, (parent, props)) in shapes.iter().enumerate() {
        d = d.auto(&common(&format!("a{i}"), parent, props));
        body.push_str(&format!(r#"<draw:rect draw:style-name="a{i}" svg:x="2cm" svg:y="{}cm" svg:width="4cm" svg:height="2cm"/>"#, 1 + 2 * i));
    }
    d.page(&body)
}

/// The transparency of each stop of the shape at `at`, as the shape shows it (its own cells and those of the styles above): `None` for a stop that holds no cell.
fn stops(doc: &Document, at: usize) -> Vec<Option<f64>> {
    let page = Owner::Page(doc.pages.get(0).unwrap().id);
    let sheet = SheetRef::Shape(ShapeRef { owner: page, path: vec![u32::try_from(at).unwrap()] });
    let res = Resolver::new(doc);
    let number = |ix: u32, name: &str| {
        let found = res.resolve(&sheet, &CellAddr::in_row("FillGradient", None, RowKey::Ix(ix), name))?;
        found.value.cell?.value.as_ref()?.number()
    };
    (0..10_u32).take_while(|ix| number(*ix, "GradientStopPosition").is_some()).map(|ix| number(ix, "GradientStopColorTrans")).collect()
}

/// The share of one color of the shape's own `FillForegndTrans`, or `None`.
fn share(doc: &Document, at: usize) -> Option<f64> {
    cell(shape(doc, 0, at), "FillForegndTrans").map(|c| num(Some(c)))
}

#[test]
fn every_stop_of_a_gradient_beside_an_opacity_has_its_transparency() {
    let styles =
        [common("P", "", FILL), common("O", "", r#"draw:opacity="40%""#), common("H", "", &format!(r#"{FILL} draw:opacity="50%""#))].concat();
    let d = drawing(
        &styles,
        &[
            // The shape's own gradient and opacity.
            ("", &format!(r#"{FILL} draw:opacity="50%""#)),
            // A gradient of the parent, an opacity of the shape's own.
            ("P", r#"draw:opacity="30%""#),
            // An opacity of the parent, a gradient of the shape's own.
            ("O", FILL),
            // Three stops of the shape's own over a parent that has two.
            ("H", r#"draw:fill="gradient" draw:fill-gradient-name="T""#),
            // A gradient of transparency beside the opacity changes nothing.
            ("", &format!(r#"{FILL} draw:opacity="50%" draw:opacity-name="A""#)),
        ],
    );
    let (doc, _) = d.read();
    assert_eq!(stops(&doc, 0), [Some(0.5), Some(0.5)], "own");
    assert_eq!(share(&doc, 0), Some(0.5), "one color keeps its share");
    assert_eq!(stops(&doc, 1), [Some(0.7), Some(0.7)], "the opacity of its own over a gradient above");
    assert_eq!(stops(&doc, 2), [Some(0.6), Some(0.6)], "an opacity above");
    assert_eq!(stops(&doc, 3), [Some(0.5), Some(0.5), Some(0.5)], "more stops than the parent's");
    assert_eq!(stops(&doc, 4), [Some(0.5), Some(0.5)], "beside a gradient of transparency");
}

#[test]
fn a_default_style_s_opacity_is_the_stops_too() {
    let styles = r#"<style:default-style style:family="graphic"><style:graphic-properties draw:opacity="20%"/></style:default-style>"#;
    let (doc, _) = drawing(styles, &[("", FILL)]).read();
    assert_eq!(stops(&doc, 0), [Some(0.8), Some(0.8)]);
}

#[test]
fn an_opacity_of_the_whole_takes_back_a_see_through_from_above() {
    let styles = [common("H", "", &format!(r#"{FILL} draw:opacity="50%""#)), common("S", "H", r#"draw:fill="solid" draw:opacity="100%""#)].concat();
    let d = drawing(
        &styles,
        &[
            ("H", r#"draw:opacity="100%""#),
            // A parent that fills with one color, between the shape and the gradient above with its opacity.
            ("S", FILL),
        ],
    );
    let (doc, _) = d.read();
    assert_eq!(stops(&doc, 0), [Some(0.0), Some(0.0)], "an opacity of the whole of its own");
    assert_eq!(stops(&doc, 1), [Some(0.0), Some(0.0)], "an opacity of the whole of the parent");
}

#[test]
fn a_gradient_with_no_see_through_gains_no_cell() {
    let d = drawing("", &[("", FILL), ("", &format!(r#"{FILL} draw:opacity="100%""#)), ("", r#"draw:fill="solid" draw:opacity="50%""#)]);
    let (doc, _) = d.read();
    assert_eq!(stops(&doc, 0), [None, None], "no opacity");
    assert_eq!(stops(&doc, 1), [None, None], "an opacity of the whole");
    assert!(stops(&doc, 2).is_empty(), "one color has no stops");
    assert_eq!(share(&doc, 2), Some(0.5));
}

#[test]
fn a_style_sheet_of_a_gradient_beside_an_opacity_has_it_on_its_rows() {
    let d = drawing(&common("H", "", &format!(r#"{FILL} draw:opacity="50%""#)), &[("H", "")]);
    let (doc, _) = d.read();
    let sheet = doc.styles.iter().find(|s| s.name_u.as_deref() == Some("H")).expect("the sheet");
    let rows = sheet.sheet.section(&diacraft_doc::SectionKey::new("FillGradient", None)).expect("the stops");
    // (The rows past the stops of this gradient are deleted: the drawing has a gradient of more stops.)
    let trans: Vec<_> =
        rows.rows.iter().filter(|r| !r.del).map(|r| r.cells.get("GradientStopColorTrans").and_then(|c| c.value.as_ref()?.number())).collect();
    assert_eq!(trans, [Some(0.5), Some(0.5)]);
}
