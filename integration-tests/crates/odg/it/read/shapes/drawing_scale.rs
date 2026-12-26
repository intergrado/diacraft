//! A drawing with a scale is on paper in the file and in its own lengths in the model.
//!
//! **The oracle is the same drawing with no scale**, its places and sizes multiplied by hand: the two are read as the same shapes.

use diacraft_doc::Document;

use crate::support::drawing::{Drawing, close, cm, num, page, settings, unit};

/// The settings of the scale 1 to 50.
const FIFTY: &str = r#"<config:config-item config:name="ScaleNumerator" config:type="int">1</config:config-item><config:config-item config:name="ScaleDenominator" config:type="int">50</config:config-item>"#;

/// The styles of the shapes: a line, a padding, letters and a border radius that are lengths on paper in every drawing.
const STYLES: &str = concat!(
    r##"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#336699" svg:stroke-width="0.05cm" fo:padding-left="0.3cm" draw:shadow="visible" draw:shadow-offset-x="0.2cm"/></style:style>"##,
    r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:margin-left="0.5cm"/><style:text-properties fo:font-size="14pt"/></style:style>"#
);

/// Shapes of every kind, each length of the drawing in braces.
const SHAPES: &str = concat!(
    r#"<draw:rect draw:style-name="gr1" svg:x="{2}cm" svg:y="{3}cm" svg:width="{4}cm" svg:height="{2.5}cm" draw:corner-radius="{0.5}cm"><text:p text:style-name="P1">words</text:p></draw:rect>"#,
    r#"<draw:custom-shape draw:style-name="gr1" svg:width="{4}cm" svg:height="{2}cm" draw:transform="rotate (0.5) translate ({6}cm {7.25}cm)"><text:p/><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 Z N" draw:glue-points="0 0 21600 10800"/></draw:custom-shape>"#,
    r#"<draw:line draw:style-name="gr1" svg:x1="{1}cm" svg:y1="{2}cm" svg:x2="{5}cm" svg:y2="{4}cm"/>"#,
    r#"<draw:polyline draw:style-name="gr1" svg:x="{1}cm" svg:y="{9}cm" svg:width="{3}cm" svg:height="{2}cm" svg:viewBox="0 0 3000 2000" draw:points="0,0 3000,0 3000,2000"/>"#,
    r#"<draw:ellipse draw:style-name="gr1" svg:cx="{8}cm" svg:cy="{12}cm" svg:rx="{2}cm" svg:ry="{1}cm"/>"#,
    r#"<draw:g><draw:rect draw:style-name="gr1" svg:x="{10}cm" svg:y="{3}cm" svg:width="{4}cm" svg:height="{2}cm"/><draw:rect draw:style-name="gr1" svg:x="{12}cm" svg:y="{8}cm" svg:width="{1}cm" svg:height="{1}cm"/></draw:g>"#,
    r#"<draw:connector draw:style-name="gr1" draw:type="line" svg:x1="{3}cm" svg:y1="{20}cm" svg:x2="{9}cm" svg:y2="{22}cm" svg:d="M {3000} {20000} L {9000} {22000}" svg:viewBox="0 0 {6000} {2000}"/>"#,
);

/// The shape of the master page, each length of the drawing in braces.
const OF_MASTER: &str = r#"<draw:rect draw:style-name="gr1" svg:x="{1}cm" svg:y="{1}cm" svg:width="{2}cm" svg:height="{0.5}cm"/>"#;

/// A drawing of the page size, the master page's shape and the shapes given.
fn drawing((width, height): (&str, &str), of_master: &str, shapes: &str) -> Drawing {
    let mut d = Drawing::a4().auto(STYLES).page(shapes);
    d.styles_auto = d.styles_auto.replace("21cm", width).replace("29.7cm", height) + STYLES;
    d.masters = d.masters.replace(
        r#"<style:master-page style:name="Default" style:page-layout-name="PM1"/>"#,
        &format!(r#"<style:master-page style:name="Default" style:page-layout-name="PM1">{of_master}</style:master-page>"#),
    );
    d
}

/// `text` with each number in braces as it is, or fifty times it.
fn lengths(text: &str, by: f64) -> String {
    let mut out = String::new();
    for (at, piece) in text.split(['{', '}']).enumerate() {
        if at % 2 == 1 { out.push_str(&(piece.parse::<f64>().unwrap() * by).to_string()) } else { out.push_str(piece) }
    }
    out
}

/// The shapes on paper, one of the master page's too, in a drawing of 1 to 50.
pub(crate) fn one_to_fifty() -> Drawing {
    let mut paper = drawing(("21cm", "29.7cm"), &lengths(OF_MASTER, 1.0), &lengths(SHAPES, 1.0));
    paper.settings = Some(settings(FIFTY));
    paper
}

#[test]
fn a_drawing_of_one_to_fifty_reads_as_the_same_drawing_in_real_size() {
    let real = drawing(("1050cm", "1485cm"), &lengths(OF_MASTER, 50.0), &lengths(SHAPES, 50.0));
    let ((paper, said), (real, _)) = (one_to_fifty().read(), real.read());
    assert!(said.warnings.is_empty(), "{:?}", said.warnings);
    let shapes = |doc: &Document| doc.pages.iter().map(|page| page.shapes.clone()).collect::<Vec<_>>();
    assert_eq!(paper.pages.len(), 2, "the page and that of its master page");
    let (a, b) = (shapes(&paper), shapes(&real));
    for (on, (a, b)) in a.iter().zip(&b).enumerate() {
        assert_eq!(a.len(), b.len());
        for (a, b) in a.iter().zip(b.iter()) {
            assert_eq!(a, b, "page {on}");
        }
    }
    for name in ["PageWidth", "PageHeight", "PageLeftMargin", "PageTopMargin"] {
        assert_eq!(page(&paper, 0).sheet.cell(name), page(&real, 0).sheet.cell(name), "{name}");
    }
}

#[test]
fn odg_shapes_scale_items_in_the_page_s_unit() {
    let mut d = Drawing::a4();
    d.settings = Some(settings(FIFTY));
    let (doc, _) = d.page("").read();
    let s = &page(&doc, 0).sheet;
    close(num(s.cell("PageScale")), cm(1.0));
    close(num(s.cell("DrawingScale")), cm(50.0));
    assert_eq!(unit(s.cell("DrawingScale")), Some("CM"));
    // The file names no family of scales, so the scale is a custom one: a page that says no scale is one a drop does not follow.
    close(num(s.cell("DrawingScaleType")), 3.0);
    let (doc, _) = Drawing::a4().page("").read();
    close(num(page(&doc, 0).sheet.cell("DrawingScale")), cm(1.0));
    assert!(page(&doc, 0).sheet.cell("DrawingScaleType").is_none(), "a page of 1 to 1 has no scale to name");
}
