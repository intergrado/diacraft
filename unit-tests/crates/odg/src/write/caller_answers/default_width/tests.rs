use super::*;
use crate::Limits;

/// A flat drawing with the common styles `common`.
fn read(common: &str) -> Document {
    let file = format!(
        concat!(
            r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
            r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
            r#"office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3"><office:styles>{}</office:styles>"#,
            r#"<office:body><office:drawing><draw:page draw:name="Page1"/></office:drawing></office:body></office:document>"#
        ),
        common
    );
    crate::read(file.as_bytes(), &Limits::default()).unwrap_or_else(|e| panic!("not read: {e}")).0
}

#[test]
fn only_the_default_graphic_style_says_the_width_of_a_line_with_none() {
    let style = |head: &str, family: &str, attrs: &str| {
        format!(r#"<style:{head} style:family="{family}"><style:graphic-properties {attrs}/></style:{}>"#, head.split(' ').next().unwrap())
    };
    let said = |common: String| default_line_width_is_said(&read(&common));
    assert!(said(style("default-style", "graphic", r#"svg:stroke-width="0cm" draw:fill="none""#)));
    assert!(!said(style("default-style", "graphic", r#"draw:fill="none""#)));
    assert!(!said(style(r#"style style:name="A""#, "graphic", r#"svg:stroke-width="0.1cm""#)));
    assert!(!said(String::new()));
    assert!(!default_line_width_is_said(&Document::empty()));
}
