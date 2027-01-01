//! The connectors whose element holds no path are listed for the engine to route, each by its page and its `ID`. Every drawing is
//! composed for the test.

use diacraft_doc::{Document, Shape};
use diacraft_odg::{Skew, Unrouted};

use crate::support::drawing::{Drawing, only, rows};

/// A connector with `more` attributes.
fn connector(name: &str, more: &str) -> String {
    format!(r#"<draw:connector draw:name="{name}" svg:x1="2cm" svg:y1="5cm" svg:x2="8cm" svg:y2="2cm" {more}/>"#)
}

fn find<'a>(shapes: impl Iterator<Item = &'a Shape>, name: &str) -> Option<u32> {
    let mut left: Vec<&Shape> = shapes.collect();
    while let Some(shape) = left.pop() {
        if shape.name_u.as_deref() == Some(name) {
            return Some(shape.id);
        }
        left.extend(shape.children.iter().map(|s| &**s));
    }
    None
}

/// The connector `name` of page `page`, as the report lists it.
fn listed(doc: &Document, page: usize, name: &str) -> Unrouted {
    let id = find(doc.pages.get(page).unwrap().shapes.iter().map(|s| &**s), name).unwrap_or_else(|| panic!("no shape {name} on page {page}"));
    Unrouted { page, id, skew: None }
}

#[test]
fn a_connector_with_no_path_is_listed_whatever_its_kind() {
    for kind in ["", r#"draw:type="standard""#, r#"draw:type="lines""#, r#"draw:type="line""#, r#"draw:type="curve""#] {
        let (doc, report) = Drawing::a4().page(&connector("K", kind)).read();
        assert_eq!(report.unrouted, [listed(&doc, 0, "K")], "{kind}");
        assert_eq!(rows(only(&doc), 0), 2, "the straight line between its ends");
    }
}

#[test]
fn a_connector_with_a_path_and_a_line_are_not_listed() {
    let shapes = [
        connector("P", r#"svg:viewBox="0 0 6001 3001" svg:d="M 2000 5000 h 3000 v -3000 h 3000""#),
        r#"<draw:line svg:x1="2cm" svg:y1="5cm" svg:x2="8cm" svg:y2="2cm"/>"#.to_owned(),
        r#"<draw:rect svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="2cm"/>"#.to_owned(),
    ];
    let (_, report) = Drawing::a4().page(&shapes.concat()).read();
    assert_eq!(report.unrouted, []);
}

#[test]
fn the_connectors_of_every_page_and_of_a_group_are_listed_in_the_order_of_the_file() {
    let grouped = format!("<draw:g><draw:g>{}</draw:g>{}</draw:g>", connector("deep", ""), connector("member", ""));
    let (doc, report) = Drawing::a4().page(&connector("one", "")).page("").page(&[grouped, connector("last", "")].concat()).read();
    let expected = [listed(&doc, 0, "one"), listed(&doc, 2, "deep"), listed(&doc, 2, "member"), listed(&doc, 2, "last")];
    assert_eq!(report.unrouted, expected);
}

#[test]
fn a_connector_of_a_master_page_is_listed_on_the_background_page() {
    let mut drawing = Drawing::a4().page("");
    drawing.masters = drawing.masters.replace(
        r#"<style:master-page style:name="Default" style:page-layout-name="PM1"/>"#,
        &format!(r#"<style:master-page style:name="Default" style:page-layout-name="PM1">{}</style:master-page>"#, connector("K", "")),
    );
    let (doc, report) = drawing.read();
    let page = doc.pages.iter().position(|page| page.shapes.iter().any(|s| s.name_u.as_deref() == Some("K"))).unwrap();
    assert!(page > 0, "the master page is read as a page after those of the drawing");
    assert_eq!(report.unrouted, [listed(&doc, page, "K")]);
}

/// The skew of a connector with no path is all the file says of its route, with the ids of the glue points it names, whatever rows those are.
#[test]
fn a_connector_with_no_path_is_listed_with_its_skew() {
    let shape = r#"<draw:rect draw:id="r" svg:x="8cm" svg:y="1cm" svg:width="2cm" svg:height="2cm"/>"#;
    let skew = |said: &str, named| Some(Box::new(Skew { said: said.into(), named }));
    let long = " 1cm".repeat(100);
    for (more, expected) in [
        (r#"draw:line-skew="-1cm 0.5cm""#.to_owned(), skew("-1cm 0.5cm", [None, None])),
        (r#"draw:line-skew="1cm" draw:end-shape="r" draw:end-glue-point="3""#.to_owned(), skew("1cm", [None, Some(3)])),
        (r#"draw:line-skew="1cm" draw:start-shape="r" draw:start-glue-point="7" draw:end-shape="r""#.to_owned(), skew("1cm", [Some(7), None])),
        (r#"draw:line-skew="""#.to_owned(), None),
        (format!(r#"draw:line-skew="{long}""#), None),
    ] {
        let (doc, report) = Drawing::a4().page(&[shape, &connector("K", &more)].concat()).read();
        assert_eq!(report.unrouted, [Unrouted { skew: expected, ..listed(&doc, 0, "K") }], "{more}");
    }
}
