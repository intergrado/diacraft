use super::*;
use crate::Limits;

/// A flat drawing with the common styles `common`, the automatic styles `automatic` and one connector of the style `C`.
fn read(common: &str, automatic: &str) -> Document {
    let file = format!(
        concat!(
            r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
            r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
            r#"office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3"><office:styles>{}</office:styles>"#,
            r#"<office:automatic-styles>{}</office:automatic-styles><office:body><office:drawing><draw:page draw:name="Page1">"#,
            r#"<draw:connector draw:style-name="C" svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="4cm"/>"#,
            r#"</draw:page></office:drawing></office:body></office:document>"#
        ),
        common, automatic
    );
    crate::read(file.as_bytes(), &Limits::default()).unwrap_or_else(|e| panic!("not read: {e}")).0
}

/// The rooms of the connector, in thousandths of a centimetre.
fn rooms(common: &str, automatic: &str) -> [(i64, i64); 2] {
    let doc = read(common, automatic);
    let connector = doc.pages.get(0).and_then(|page| page.shapes.get(0)).unwrap();
    LineSpacings::of(&doc).of_connector(connector).map(|(across, down)| ((across * 2540.0).round() as i64, (down * 2540.0).round() as i64))
}

/// A graphic style that sets `attrs`.
fn style(head: &str, attrs: &str) -> String {
    format!(r#"<style:{head} style:family="graphic"><style:graphic-properties {attrs}/></style:{}>"#, head.split(' ').next().unwrap())
}

#[test]
fn a_style_that_sets_no_room_has_half_a_centimetre() {
    assert_eq!(rooms("", ""), [(500, 500), (500, 500)]);
    assert_eq!(rooms("", &style(r#"style style:name="C""#, r#"draw:stroke="solid""#)), [(500, 500), (500, 500)]);
}

#[test]
fn a_connector_takes_each_room_from_the_nearest_style_that_sets_it() {
    let default = style(
        "default-style",
        r#"draw:start-line-spacing-horizontal="0.1cm" draw:start-line-spacing-vertical="0.2cm" draw:end-line-spacing-horizontal="3mm" draw:end-line-spacing-vertical="0.4cm""#,
    );
    let far = style(r#"style style:name="Far""#, r#"draw:start-line-spacing-vertical="1.2cm" draw:end-line-spacing-horizontal="1.3cm""#);
    let near = style(r#"style style:name="Near" style:parent-style-name="Far""#, r#"draw:end-line-spacing-horizontal="2.3cm""#);
    let own = |parent: &str| style(&format!(r#"style style:name="C"{parent}"#), r#"draw:end-line-spacing-vertical="3.4cm""#);
    assert_eq!(rooms(&default, ""), [(100, 200), (300, 400)]);
    assert_eq!(rooms(&default, &own("")), [(100, 200), (300, 3400)]);
    let common = format!("{default}{far}{near}");
    assert_eq!(rooms(&common, &own(r#" style:parent-style-name="Near""#)), [(100, 1200), (2300, 3400)]);
    assert_eq!(rooms(&common, &own(r#" style:parent-style-name="Far""#)), [(100, 1200), (1300, 3400)]);
}

#[test]
fn a_room_that_is_no_length_is_not_set() {
    let own = style(
        r#"style style:name="C""#,
        r#"draw:start-line-spacing-horizontal="wide" draw:end-line-spacing-horizontal="-1cm" draw:end-line-spacing-vertical="0cm""#,
    );
    assert_eq!(rooms("", &own), [(500, 500), (500, 0)]);
}

/// Styles that follow one another in a ring end the search.
#[test]
fn styles_in_a_ring_are_followed_no_further_than_the_most() {
    let mut doc = read(&style(r#"style style:name="A""#, r#"draw:stroke="none""#), "");
    let last = doc.styles.len() - 1;
    let ring = std::sync::Arc::make_mut(doc.styles.get_mut(last).unwrap());
    std::sync::Arc::make_mut(&mut ring.sheet).links.line = Some(ring.id);
    let shape = Shape { sheet: ring.sheet.clone(), ..Shape::default() };
    let rooms = LineSpacings::of(&doc).of_connector(&shape);
    assert!(rooms.iter().all(|room| (room.0 - DEFAULT).abs() < 1e-12 && (room.1 - DEFAULT).abs() < 1e-12));
}
