use diacraft_odg::{Limits, ReadReport};

use super::super::flatten::{Flattened, Look, flatten_model};
use super::*;

/// The height of the page, in centimetres.
const HIGH: f64 = 29.7;

/// The style of every shape and connector that names none of its own: no line and no words.
const BARE: &str = r##"<style:style style:name="bare" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:fill="solid" draw:fill-color="#3465a4"/></style:style>"##;

/// Two shapes and a connector between their facing sides.
const JOINED: &str = r#"draw:start-shape="a" draw:start-glue-point="1" draw:end-shape="b" draw:end-glue-point="3""#;

/// A flat drawing of one A4 page with `shapes`, the automatic styles `styles` beside [`BARE`] and the common styles `common`.
pub(super) fn read(common: &str, styles: &str, shapes: &str) -> (Document, ReadReport) {
    let file = format!(
        concat!(
            r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
            r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
            r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" "#,
            r#"office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3"><office:styles>{}</office:styles><office:automatic-styles>"#,
            r#"<style:page-layout style:name="PM1"><style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm"/></style:page-layout>{}{}"#,
            r#"</office:automatic-styles><office:master-styles><style:master-page style:name="Default" style:page-layout-name="PM1"/></office:master-styles>"#,
            r#"<office:body><office:drawing><draw:page draw:name="p1" draw:master-page-name="Default">{}</draw:page></office:drawing></office:body></office:document>"#
        ),
        common, BARE, styles, shapes
    );
    super::super::read_odg(file.as_bytes(), &Limits::default()).unwrap()
}

/// A rectangle with the ids `id`, on the style `style`, at (`x`, `y`) centimetres from the page's top left, holding `inside`.
pub(super) fn rect(id: &str, style: &str, [x, y, w, h]: [f64; 4], inside: &str) -> String {
    format!(
        concat!(
            r#"<draw:custom-shape draw:style-name="{style}" draw:name="{id}" xml:id="{id}" draw:id="{id}" svg:x="{x}cm" svg:y="{y}cm" svg:width="{w}cm" svg:height="{h}cm">{inside}"#,
            r#"<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#
        ),
        style = style,
        id = id,
        x = x,
        y = y,
        w = w,
        h = h,
        inside = inside
    )
}

/// A connector with the attributes `attrs` that runs from (7, 5) by a leg at x 9 to (12, 10) centimetres.
pub(super) fn connector(attrs: &str) -> String {
    format!(
        r#"<draw:connector draw:style-name="bare" draw:name="k" xml:id="k" draw:id="k" {attrs} svg:x1="7cm" svg:y1="5cm" svg:x2="12cm" svg:y2="10cm" svg:d="M 7000 5000 h 2000 v 5000 h 3000" svg:viewBox="0 0 5001 5001"/>"#
    )
}

/// What the ends of the last connector of the page of `doc` stand on, in a file made from the drawing alone.
pub(super) fn ends(doc: &Document) -> Option<[RouteEnd; 2]> {
    let flat = flatten_model(doc, &Flattened::default(), u64::MAX / 4, Look::Said).unwrap();
    let given = flat.doc.as_ref().unwrap_or(doc);
    let page = given.pages.get(0).unwrap();
    let id = page.shapes.iter().rfind(|shape| shape.sheet.cells.contains_key("BeginX")).unwrap().id;
    route_ends(given, None, &flat).get(&(page.id, id)).copied()
}

/// A place in centimetres, y down, for one in inches, y up, rounded to a thousandth.
fn on_page((x, y): (f64, f64)) -> (f64, f64) {
    let round = |v: f64| (v * 1000.0).round() / 1000.0;
    (round(x * 2.54), round(HIGH - y * 2.54))
}

fn glued(end: RouteEnd) -> GluedEnd {
    match end {
        RouteEnd::Glued(glued) => glued,
        RouteEnd::Free => panic!("a free end"),
    }
}

/// The place of an end and the ways out.
fn place(end: RouteEnd) -> ((f64, f64), Option<RouteWay>, Option<RouteWay>) {
    let glued = glued(end);
    (on_page(glued.at), glued.standard_way, glued.own_way)
}

/// The two shapes, `a` holding `inside`.
fn two(inside: &str) -> String {
    [rect("a", "bare", [3.0, 4.0, 4.0, 2.0], inside), rect("b", "bare", [12.0, 9.0, 4.0, 2.0], "")].concat()
}

#[test]
fn an_end_at_a_standard_point_leaves_by_the_side_it_is_on() {
    let (doc, _) = read("", "", &[two(""), connector(JOINED)].concat());
    let [start, end] = ends(&doc).unwrap();
    assert_eq!(place(start), ((7.0, 5.0), Some(RouteWay::Right), Some(RouteWay::Right)));
    assert_eq!(place(end), ((12.0, 10.0), Some(RouteWay::Left), Some(RouteWay::Left)));
    let [left, bottom, right, top] = glued(start).painted;
    assert_eq!((on_page((left, top)), on_page((right, bottom))), ((3.0, 4.0), (7.0, 6.0)));
    let half = 0.5 / 2.54;
    assert_eq!(glued(start).room, (half, half));
}

#[test]
fn an_end_on_a_whole_shape_stands_where_libreoffice_puts_it() {
    let (doc, _) = read("", "", &[two(""), connector(r#"draw:start-shape="a" draw:end-shape="b""#)].concat());
    let [start, end] = ends(&doc).unwrap();
    assert_eq!((place(start).0, place(start).1), ((7.0, 5.0), Some(RouteWay::Right)));
    assert_eq!((place(end).0, place(end).1), ((12.0, 10.0), Some(RouteWay::Left)));
    let (doc, _) = read("", "", &[two(""), connector(r#"draw:start-shape="a" draw:end-shape="b" draw:end-glue-point="0""#)].concat());
    assert_eq!(place(ends(&doc).unwrap()[1]), ((14.0, 9.0), Some(RouteWay::Up), Some(RouteWay::Up)));
}

#[test]
fn a_free_end_is_free() {
    let (doc, _) = read("", "", &[two(""), connector(r#"draw:end-shape="b" draw:end-glue-point="3""#)].concat());
    let [start, end] = ends(&doc).unwrap();
    assert_eq!((start, place(end).0), (RouteEnd::Free, (12.0, 10.0)));
    let (doc, _) = read("", "", &connector(""));
    assert_eq!(ends(&doc), Some([RouteEnd::Free; 2]));
}

#[test]
fn a_connector_of_another_kind_or_glued_to_a_line_is_not_told_of() {
    for attrs in [r#"draw:type="line" "#, r#"draw:type="lines" "#, r#"draw:type="curve" "#] {
        let (doc, _) = read("", "", &[two(""), connector(&format!("{attrs}{JOINED}"))].concat());
        assert_eq!(ends(&doc), None, "{attrs}");
    }
    let line = r#"<draw:line draw:style-name="bare" xml:id="a" draw:id="a" svg:x1="3cm" svg:y1="5cm" svg:x2="7cm" svg:y2="5cm"/>"#;
    let (doc, _) = read("", "", &[line, &rect("b", "bare", [12.0, 9.0, 4.0, 2.0], ""), &connector(JOINED)].concat());
    assert_eq!(ends(&doc), None);
    let (doc, _) = read("", "", &[two(""), connector(r#"draw:start-shape="a" draw:end-shape="a""#)].concat());
    assert_eq!(ends(&doc), None, "both ends on the whole of one shape");
}

#[test]
fn a_room_of_the_connectors_style_is_given_with_each_end() {
    let style = r#"<style:style style:name="wide" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:start-line-spacing-horizontal="1cm" draw:end-line-spacing-vertical="0.2cm"/></style:style>"#;
    let shape = connector(JOINED).replace(r#""bare""#, r#""wide""#);
    let (doc, _) = read("", style, &[two(""), shape].concat());
    let rooms = ends(&doc).unwrap().map(|end| glued(end).room).map(|(across, down)| ((across * 254.0).round(), (down * 254.0).round()));
    assert_eq!(rooms, [(100.0, 50.0), (50.0, 20.0)]);
}

/// The writer leaves the route of a connector that did not change as the file has it.
#[test]
fn a_shape_the_file_holds_as_it_is_is_not_looked_at() {
    let (doc, report) = read("", "", &[two(""), connector(JOINED)].concat());
    let flat = flatten_model(&doc, &Flattened::default(), u64::MAX / 4, Look::Said).unwrap();
    assert!(route_ends(&doc, Some(&report.index), &flat).is_empty());
    let change = |doc: &Document, name: &str| {
        let mut changed = doc.clone();
        let page = Arc::make_mut(changed.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|shape| shape.name_u.as_deref() == Some(name)).unwrap();
        Arc::make_mut(page.shapes.get_mut(at).unwrap()).name = Some(Arc::from("changed"));
        changed
    };
    assert!(route_ends(&change(&doc, "a"), Some(&report.index), &flat).is_empty(), "the shape it is glued to changed, and not the connector");
    assert_eq!(route_ends(&change(&doc, "k"), Some(&report.index), &flat).len(), 1);
}

#[test]
fn a_drawing_with_a_scale_is_told_of_on_paper() {
    let (mut doc, _) = read("", "", &[two(""), connector(JOINED)].concat());
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let sheet = Arc::make_mut(&mut page.sheet);
    for (cell, value) in [("PageScale", 1.0), ("DrawingScale", 2.0)] {
        sheet.cells.insert(diacraft_doc::CellName::new(cell), diacraft_doc::Cell::constant(diacraft_doc::Value::from_number(value).unwrap()));
    }
    let start = glued(ends(&doc).unwrap()[0]);
    let was = |v: f64| (v * 2.54 * 2000.0).round() / 1000.0;
    assert_eq!(((start.at.0 * 2540.0).round(), was(start.painted[0]), was(start.painted[2])), (3500.0, 3.0, 7.0));
}
