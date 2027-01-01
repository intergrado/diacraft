//! Whether a gradient turns with its shape, read from an `.odg`: LibreOffice lays a gradient out in the upright box round a
//! turned or flipped shape, so a gradient of the file has `RotateGradientWithShape` 0, also on a shape that nobody has turned yet. A gradient of DiaCraft's own name says
//! nothing, and turns with its shape as the default says. Every drawing here is written by hand.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, ShapeRef, SheetRef};

use crate::support::drawing::{Drawing, cell, num, shape};

const GRADIENT: &str = r##"<draw:gradient draw:name="G" draw:style="linear" draw:start-color="#ff0000" draw:end-color="#0000ff"/>"##;

const OURS: &str = r##"<draw:gradient draw:name="DiaCraft_20_gradient_20_0_20_900_20_ff0000p0_20_0000ffp1000" draw:style="linear" draw:start-color="#ff0000" draw:end-color="#0000ff" draw:angle="90deg"/>"##;

const FILL: &str = r#"draw:fill="gradient" draw:fill-gradient-name="G""#;

const OWN_FILL: &str = r#"draw:fill="gradient" draw:fill-gradient-name="DiaCraft_20_gradient_20_0_20_900_20_ff0000p0_20_0000ffp1000""#;

/// A common style `name` with the graphic properties `props`.
fn common(name: &str, props: &str) -> String {
    format!(r#"<style:style style:name="{name}" style:family="graphic"><style:graphic-properties {props}/></style:style>"#)
}

/// A drawing whose shapes are one rectangle for each of `shapes`: the parent style (none when empty), the graphic properties of its own style and the turn of its
/// `draw:transform` (none when empty), with `styles` in `office:styles`.
fn drawing(styles: &str, shapes: &[(&str, &str, &str)]) -> Drawing {
    let mut d = Drawing::a4().common(&format!("{GRADIENT}{OURS}{styles}"));
    let mut body = String::new();
    for (i, (parent, props, turn)) in shapes.iter().enumerate() {
        let parent = if parent.is_empty() { String::new() } else { format!(r#" style:parent-style-name="{parent}""#) };
        d = d.auto(&format!(r#"<style:style style:name="a{i}"{parent} style:family="graphic"><style:graphic-properties {props}/></style:style>"#));
        let y = 2 + 3 * i;
        let place =
            if turn.is_empty() { format!(r#"svg:x="4cm" svg:y="{y}cm""#) } else { format!(r#"draw:transform="{turn} translate (6cm {y}cm)""#) };
        body.push_str(&format!(r#"<draw:rect draw:style-name="a{i}" svg:width="4cm" svg:height="2cm" {place}/>"#));
    }
    d.page(&body)
}

/// What the shape at `at` shows of the switch: its own cell or one of a style above, `None` for none, which is the default that turns.
fn shown(doc: &Document, at: usize) -> Option<f64> {
    let page = Owner::Page(doc.pages.get(0).unwrap().id);
    let sheet = SheetRef::Shape(ShapeRef { owner: page, path: vec![u32::try_from(at).unwrap()] });
    let found = Resolver::new(doc).resolve(&sheet, &CellAddr::direct("RotateGradientWithShape"))?;
    found.value.cell?.value.as_ref()?.number()
}

/// The shape's own cell, or `None`.
fn own(doc: &Document, at: usize) -> Option<f64> {
    cell(shape(doc, 0, at), "RotateGradientWithShape").map(|c| num(Some(c)))
}

#[test]
fn a_gradient_of_the_file_does_not_turn_with_its_shape() {
    let styles = common("P", FILL);
    let (doc, _) = drawing(
        &styles,
        &[
            ("", FILL, ""),
            ("", FILL, "rotate (1.5707963267949)"),
            ("", FILL, "rotate (0.523598775598299)"),
            // A gradient of the parent style alone.
            ("P", r#"draw:stroke="none""#, ""),
            // The shape's own gradient over the parent's.
            ("P", FILL, ""),
        ],
    )
    .read();
    for at in 0..5 {
        assert_eq!(shown(&doc, at), Some(0.0), "shape {at}");
    }
    assert_eq!(own(&doc, 0), Some(0.0));
    assert_eq!(own(&doc, 3), None, "the parent says it for this one");
}

#[test]
fn a_gradient_of_diacraft_s_own_name_turns_as_the_default_says() {
    let styles = common("P", OWN_FILL);
    let (doc, _) = drawing(&styles, &[("", OWN_FILL, ""), ("", OWN_FILL, "rotate (1.5707963267949)"), ("P", "", "")]).read();
    for at in 0..3 {
        assert_eq!(shown(&doc, at), None, "shape {at}");
    }
}

#[test]
fn a_gradient_of_our_name_over_a_style_of_another_program_s_turns() {
    let styles = common("P", FILL);
    let (doc, _) = drawing(&styles, &[("P", OWN_FILL, ""), ("P", r#"draw:stroke="none""#, "")]).read();
    assert_eq!(shown(&doc, 0), Some(1.0), "the shape's own gradient is ours");
    assert_eq!(shown(&doc, 1), Some(0.0), "the parent's is not");
}

#[test]
fn a_fill_that_is_no_gradient_gains_no_cell() {
    let (doc, _) = drawing(
        "",
        &[
            ("", r##"draw:fill="solid" draw:fill-color="#00ff00""##, "rotate (1.5707963267949)"),
            ("", r#"draw:fill="none""#, "rotate (1.5707963267949)"),
        ],
    )
    .read();
    assert_eq!(shown(&doc, 0), None);
    assert_eq!(shown(&doc, 1), None);
}
