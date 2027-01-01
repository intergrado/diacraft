//! The paper and the growth that the reader gives a page of a drawing of another program, and what a save
//! does with them: they are what the reader gives, as the size is, and a save writes none of them into the layout.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Value};
use diacraft_odg::{Limits, OriginalPackage, WriteOptions, Written, write_with};

use crate::support::drawing::{Drawing, page, settings};
use crate::write::plan::write_core::{Open, has_part, move_by, open, part};

const DIACRAFT: &str = "DiaCraft/document.xml";

const QUARTER: &str = r#"<config:config-item config:name="ScaleNumerator" config:type="int">1</config:config-item><config:config-item config:name="ScaleDenominator" config:type="int">4</config:config-item>"#;

/// A drawing whose one page has a layout of `width` by `height`, with `way` added to its properties, and a rectangle.
fn drawing((width, height): (&str, &str), way: &str) -> Drawing {
    let shape = r#"<draw:rect svg:x="2cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"/>"#;
    let mut d = Drawing::a4().page(shape);
    d.styles_auto = format!(
        r#"<style:page-layout style:name="PM1"><style:page-layout-properties fo:page-width="{width}" fo:page-height="{height}"{way}/></style:page-layout>"#
    );
    d
}

fn landscape_a4() -> Drawing {
    drawing(("29.7cm", "21cm"), "")
}

/// What the page says of its paper and its growth: the paper, the way it is held and `DrawingResizeType`.
fn said(doc: &Document) -> (Option<f64>, Option<f64>, Option<f64>) {
    let number = |name: &str| page(doc, 0).sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number());
    (number("PaperKind"), number("PrintPageOrientation"), number("DrawingResizeType"))
}

fn set(doc: &mut Document, name: &str, value: &str) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    Arc::make_mut(&mut page.sheet).cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
}

fn saved(open: &Open) -> Written {
    write_with(&open.doc, Some(&OriginalPackage { bytes: &open.bytes, index: &open.index }), &WriteOptions::default()).unwrap()
}

fn read_back(bytes: &[u8]) -> Document {
    diacraft_odg::read(bytes, &Limits::default()).unwrap().0
}

#[test]
fn a_page_takes_the_paper_of_its_size_and_the_way_the_layout_does_not_say() {
    for (what, drawing, want) in [
        ("across", landscape_a4(), (Some(9.0), Some(2.0))),
        ("across, said", drawing(("29.7cm", "21cm"), r#" style:print-orientation="landscape""#), (Some(9.0), Some(2.0))),
        ("upright paper said", drawing(("29.7cm", "21cm"), r#" style:print-orientation="portrait""#), (Some(9.0), Some(1.0))),
        ("no paper", drawing(("20cm", "10cm"), ""), (None, Some(2.0))),
    ] {
        let (doc, _) = drawing.read();
        assert_eq!(said(&doc), (want.0, want.1, Some(2.0)), "{what}");
    }
}

/// The size on paper is the layout's: the drawing's scale is not part of it.
#[test]
fn a_page_at_a_scale_takes_the_paper_of_its_size_on_paper() {
    let mut d = landscape_a4();
    d.settings = Some(settings(QUARTER));
    let (doc, _) = d.read();
    assert_eq!(said(&doc), (Some(9.0), Some(2.0), Some(2.0)));
    let width = page(&doc, 0).sheet.cell("PageWidth").and_then(|cell| cell.value.as_ref()?.number()).unwrap();
    assert!((width - 118.8 / 2.54).abs() < 1e-6, "{width}");
}

#[test]
fn a_page_whose_layout_gives_no_size_says_nothing_of_its_paper() {
    let mut d = Drawing::a4().page("");
    d.styles_auto = r#"<style:page-layout style:name="PM1"><style:page-layout-properties/></style:page-layout>"#.to_owned();
    let (doc, _) = d.read();
    assert_eq!(said(&doc), (None, None, Some(2.0)));
}

#[test]
fn the_cells_the_reader_gives_are_no_edit_and_no_part_of_a_save_of_another_change() {
    let mut open = open(&landscape_a4());
    let unchanged = saved(&open);
    assert!(!unchanged.edited && unchanged.bytes == open.bytes, "a save with no change keeps the bytes");
    move_by(&mut open.doc, 0, 1, 1.0, 0.5);
    let written = saved(&open);
    let styles = part(&written.bytes, "styles.xml");
    assert_eq!(styles.matches("<style:page-layout ").count(), 1, "{styles}");
    assert!(!styles.contains("print-orientation"), "no orientation is put in: {styles}");
    if has_part(&written.bytes, DIACRAFT) {
        let data = part(&written.bytes, DIACRAFT);
        assert!(!data.contains("<diacraft:page"), "no entry for the page for the two cells: {data}");
    }
    assert_eq!(said(&read_back(&written.bytes)), (Some(9.0), Some(2.0), Some(2.0)));
}

#[test]
fn a_page_that_is_given_an_entry_keeps_its_paper_and_the_way_it_is_held() {
    let mut open = open(&landscape_a4());
    set(&mut open.doc, "RouteStyle", "2");
    let written = saved(&open);
    assert!(part(&written.bytes, DIACRAFT).contains("<diacraft:page"), "an entry");
    let back = read_back(&written.bytes);
    assert_eq!(said(&back), (Some(9.0), Some(2.0), Some(2.0)));
    assert_eq!(page(&back, 0).sheet.cell("RouteStyle").and_then(|cell| cell.value.as_ref()?.number()), Some(2.0));
}

#[test]
fn a_page_that_grows_by_itself_stays_so_through_a_save() {
    let mut open = open(&landscape_a4());
    set(&mut open.doc, "DrawingResizeType", "1");
    let written = saved(&open);
    assert_eq!(said(&read_back(&written.bytes)), (Some(9.0), Some(2.0), Some(1.0)));
}
