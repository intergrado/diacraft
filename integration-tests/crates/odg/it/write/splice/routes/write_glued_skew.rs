//! A connector of the file whose end is written free onto another connector, the old glue point off the tag, and its `draw:line-skew`.

use std::sync::Arc;

use diacraft_odg::{GluedEnd, OriginalPackage, RouteEnd, RouteEnds, RouteWay, WriteOptions, Written, write_with};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{open, part, shape_mut};
use crate::write::shapes::write_new::{connector, push_shape};
use crate::write::splice::routes::write_untouched_routes::set_route;
use crate::write::splice::write_glue::glue_end;

const CM_PER_INCH: f64 = 2.54;
const PAGE_H: f64 = 29.7;
const ROOM: f64 = 0.5 / CM_PER_INCH;

fn inches(cm: f64) -> f64 {
    cm / CM_PER_INCH
}

/// The box of all paints of a shape at (`x`, `y`) cm from the page's top left, `w` by `h`, in inches from the page's lower left: left, bottom, right, top.
fn painted((x, y, w, h): (f64, f64, f64, f64)) -> [f64; 4] {
    [inches(x), inches(PAGE_H - y - h), inches(x + w), inches(PAGE_H - y)]
}

/// A right-angled connector K from A's right side to glue point 4 of custom shape B, at (7, 5) to (12, 10) cm. The file's path has its middle leg at x 9 cm, and the test routes it anew at 8.5 cm.
fn fixture() -> Drawing {
    let a = r#"<draw:rect xml:id="a" draw:id="a" draw:name="A" svg:x="3cm" svg:y="4cm" svg:width="4cm" svg:height="2cm"/>"#;
    let b = r#"<draw:custom-shape xml:id="b" draw:id="b" draw:name="B" svg:x="12cm" svg:y="9cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle" draw:glue-points="0 10800 0 0 0 21600 21600 10800"/></draw:custom-shape>"#;
    let k = r#"<draw:connector xml:id="k" draw:id="k" draw:name="K" draw:start-shape="a" draw:start-glue-point="1" draw:end-shape="b" draw:end-glue-point="4" svg:x1="7cm" svg:y1="5cm" svg:x2="12cm" svg:y2="10cm" svg:d="M 7000 5000 L 9000 5000 L 9000 10000 L 12000 10000" svg:viewBox="0 0 5001 5001"/>"#;
    Drawing::a4().page(&[a, b, k].concat())
}

fn save(doc: &diacraft_doc::Document, bytes: &[u8], index: &diacraft_odg::ShapeIndex, route_ends: RouteEnds) -> Written {
    let options = WriteOptions { route_ends, ..WriteOptions::default() };
    write_with(doc, Some(&OriginalPackage { bytes, index }), &options).unwrap_or_else(|e| panic!("the save is refused: {e}"))
}

fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let at = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    Some(&tag[at..at + tag[at..].find('"')?])
}

/// The end of K reconnected to a place on a new connector N is written free, and the old `draw:end-glue-point` off the tag is not read as its glue point.
#[test]
fn a_free_end_loosened_onto_a_connector_does_not_take_the_old_glue_point_for_its_skew() {
    let o = open(&fixture());
    let mut doc = o.doc.clone();
    push_shape(&mut doc, connector(4, (10.0, PAGE_H - 10.0, 14.0, PAGE_H - 10.0)));
    glue_end(&mut doc, 3, false, Some((4, 100)), (12.0, PAGE_H - 10.0));
    // (A skew goes with a route that the save writes: the connector is routed anew, as it is when its end moves to another shape.)
    set_route(shape_mut(&mut doc, 0, 3), &[("MoveTo", (7.0, 5.0)), ("LineTo", (8.5, 5.0)), ("LineTo", (8.5, 10.0)), ("LineTo", (12.0, 10.0))]);
    let end = GluedEnd {
        at: (inches(12.0), inches(PAGE_H - 10.0)),
        standard_way: Some(RouteWay::Left),
        own_way: None,
        painted: painted((12.0, 9.0, 4.0, 2.0)),
        room: (ROOM, ROOM),
    };
    let start = GluedEnd {
        at: (inches(7.0), inches(PAGE_H - 5.0)),
        standard_way: Some(RouteWay::Right),
        own_way: Some(RouteWay::Right),
        painted: painted((3.0, 4.0, 4.0, 2.0)),
        room: (ROOM, ROOM),
    };
    let mut ends = std::collections::HashMap::new();
    ends.insert((0, 3), [RouteEnd::Glued(start), RouteEnd::Glued(end)]);
    let saved = save(&doc, &o.bytes, &o.index, Arc::new(ends));
    let content = part(&saved.bytes, "content.xml");
    let at = content.find("draw:name=\"K\"").expect("the connector K");
    let tag = &content[content[..at].rfind('<').expect("its start")..];
    let tag = &tag[..tag.find('>').expect("its end")];
    assert_eq!(attr(tag, "draw:end-shape"), None, "the end is written free: {tag}");
    assert_eq!(attr(tag, "draw:end-glue-point"), None, "the old glue point is gone: {tag}");
    assert_eq!(attr(tag, "draw:line-skew"), Some("-1cm"), "the skew is the free end's: {tag}");
}
