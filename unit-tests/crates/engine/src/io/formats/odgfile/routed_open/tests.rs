//! What the routing at the open leaves of a connector as its file has it. The drawing is written by hand from the ODF standard.

use diacraft_doc::{Passthrough, Placed, RawNode};

use super::*;

/// A flat drawing of one A4 page: two rectangles, and a connector with words that has no path. Its route goes down from A and then right into B, so that the longer leg, where the words stand, is
/// not at the middle of the line between the ends.
const DRAWING: &str = concat!(
    r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
    r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
    r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" "#,
    r#"office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3"><office:styles/><office:automatic-styles>"#,
    r#"<style:page-layout style:name="PM1"><style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm"/></style:page-layout></office:automatic-styles><office:master-styles>"#,
    r#"<style:master-page style:name="Default" style:page-layout-name="PM1"/></office:master-styles><office:body><office:drawing>"#,
    r#"<draw:page draw:name="p1" draw:master-page-name="Default">"#,
    r#"<draw:rect draw:name="A" draw:id="a" svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"/>"#,
    r#"<draw:rect draw:name="B" draw:id="b" svg:x="16cm" svg:y="19cm" svg:width="2cm" svg:height="2cm"/>"#,
    r#"<draw:connector draw:name="K" svg:x1="2cm" svg:y1="2cm" svg:x2="16cm" svg:y2="20cm" draw:start-shape="a" draw:start-glue-point="2" "#,
    r#"draw:end-shape="b" draw:end-glue-point="3"><text:p>words</text:p></draw:connector>"#,
    r#"</draw:page></office:drawing></office:body></office:document>"#
);

/// The place of the connector among the shapes of the page.
fn place_of_connector(doc: &Document) -> usize {
    doc.pages.get(0).unwrap().shapes.iter().position(|shape| shape.name_u.as_deref() == Some("K")).unwrap()
}

/// How many cells a shape has, and how many cells and sections.
fn children(shape: &Shape) -> [usize; 2] {
    let cells = shape.sheet.cells.len();
    [cells, cells + shape.sheet.sections.len()]
}

/// How many cells and sections stand before each of `nodes`.
fn places(nodes: &Passthrough) -> Vec<usize> {
    nodes.iter().map(|node| usize::try_from(node.after).unwrap()).collect()
}

/// The routing gives a connector with words cells that it had not. A node of the file behind the cells stays between them and the route, and one behind the route stays behind it.
#[test]
fn an_unknown_node_beside_the_cells_of_a_routed_connector_stays_in_its_place() {
    let (mut doc, mut report) = diacraft_odg::read(DRAWING.as_bytes(), &diacraft_odg::Limits::default()).unwrap();
    let at = place_of_connector(&doc);
    let shape = Arc::make_mut(Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.get_mut(at).unwrap());
    let read = children(shape);
    let held = read.map(|after| Placed { after: u32::try_from(after).unwrap(), node: RawNode::Comment(Arc::from("theirs")) });
    shape.passthrough = Passthrough::from_nodes(held.to_vec());
    Arc::make_mut(&mut shape.sheet).passthrough = shape.passthrough.clone();

    assert_eq!(route(&mut doc, &mut report), 0, "the connector is routed");

    let shape = doc.pages.get(0).unwrap().shapes.get(at).unwrap();
    let now = children(shape);
    assert!(now[0] > read[0], "the place of the words takes cells of its own: {read:?}, {now:?}");
    assert_eq!(places(&shape.sheet.passthrough), now, "the nodes of the sheet");
    assert_eq!(places(&shape.passthrough), now, "the nodes of the shape");
}
