use super::*;
use crate::Limits;

const FAMILY_P: &str = "paragraph";
const RED: &str = r##"fo:color="#ff0000""##;
const AUTOMATIC: &str = r#"style:use-window-font-color="true""#;

fn style(name: &str, family: &str, parent: &str, text: &str) -> String {
    let parent = if parent.is_empty() { String::new() } else { format!(r#" style:parent-style-name="{parent}""#) };
    format!(r#"<style:style style:name="{name}" style:family="{family}"{parent}><style:text-properties {text}/></style:style>"#)
}

/// A flat drawing of the common styles `common` and the automatic ones `auto`, with one shape for each pair of `shapes`: its graphic style and the style of its one paragraph.
fn read(common: &[String], auto: &[String], shapes: &[(&str, &str)]) -> Document {
    let named = |attribute: &str, name: &str| if name.is_empty() { String::new() } else { format!(r#" {attribute}="{name}""#) };
    let shapes: String = shapes
        .iter()
        .map(|(graphic, paragraph)| {
            let (graphic, paragraph) = (named("draw:style-name", graphic), named("text:style-name", paragraph));
            format!(r#"<draw:rect{graphic} svg:width="3cm" svg:height="4cm"><text:p{paragraph}>words</text:p></draw:rect>"#)
        })
        .collect();
    let file = format!(
        concat!(
            r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
            r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
            r#"xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" "#,
            r#"office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3"><office:styles>{}</office:styles>"#,
            r#"<office:automatic-styles>{}</office:automatic-styles><office:body><office:drawing><draw:page draw:name="Page1">{}</draw:page>"#,
            r#"</office:drawing></office:body></office:document>"#
        ),
        common.concat(),
        auto.concat(),
        shapes
    );
    crate::read(file.as_bytes(), &Limits::default()).unwrap_or_else(|e| panic!("not read: {e}")).0
}

/// What is said of each shape of `doc`.
fn over(doc: &Document) -> Vec<bool> {
    let styles = ColouredStyles::of(doc, &mut 0);
    doc.pages.get(0).unwrap().shapes.iter().map(|shape| styles.are_over(shape, &mut 0)).collect()
}

#[test]
fn a_graphic_style_with_a_colour_is_over_the_letters_and_one_with_the_mark_is_not() {
    let auto = [
        style("gr1", "graphic", "", RED),
        style("gr2", "graphic", "", r#"fo:font-size="20pt""#),
        style("gr3", "graphic", "", &format!("{RED} {AUTOMATIC}")),
    ];
    assert_eq!(over(&read(&[], &auto, &[("gr1", ""), ("gr2", ""), ("gr3", ""), ("", "")])), [true, false, false, false]);
}

#[test]
fn the_nearest_paragraph_style_that_says_something_decides() {
    let common = [
        style("Red", FAMILY_P, "", RED),
        style("Under", FAMILY_P, "Red", r#"fo:font-size="20pt""#),
        style("Ended", FAMILY_P, "Under", AUTOMATIC),
        style("Plain", FAMILY_P, "", r#"fo:font-size="20pt""#),
    ];
    let auto = [
        style("P1", FAMILY_P, "Under", r#"fo:font-size="10pt""#),
        style("P2", FAMILY_P, "Under", AUTOMATIC),
        style("P3", FAMILY_P, "Plain", RED),
        style("P4", FAMILY_P, "Ended", r#"fo:font-size="10pt""#),
    ];
    let shapes = [("", "P1"), ("", "P2"), ("", "P3"), ("", "P4"), ("", "Under"), ("", "Ended"), ("", "Plain")];
    assert_eq!(over(&read(&common, &auto, &shapes)), [true, false, true, false, true, false, false]);
}

#[test]
fn parents_that_go_round_in_a_ring_say_nothing_and_each_style_is_one_step() {
    let common = [style("A", FAMILY_P, "B", r#"fo:font-size="20pt""#), style("B", FAMILY_P, "A", r#"fo:font-size="20pt""#)];
    let doc = read(&common, &[], &[("", "A")]);
    assert_eq!(over(&doc), [false]);
    let mut steps = 0;
    ColouredStyles::of(&doc, &mut steps);
    let kept = doc.ext.get().map_or(0, |data| data.odf.styles.len());
    assert_eq!(steps, (kept + doc.styles.len()) as u64);
}
