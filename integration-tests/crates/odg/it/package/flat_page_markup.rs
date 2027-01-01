use diacraft_doc::{Document, RawNode, TextPart, Value};
use diacraft_odg::{Limits, OriginalPackage, WriteOptions, read, write_with};

use crate::package::flat::Flat;
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open_bytes};

const RECT: &str = r#"<draw:rect svg:x="2cm" svg:y="2cm" svg:width="10cm" svg:height="5cm"><text:p>A box</text:p></draw:rect>"#;
const TEXT_BOX: &str = r#"<draw:text-box svg:x="1cm" svg:y="1cm" svg:width="8cm" svg:height="1cm"><text:p>words</text:p></draw:text-box>"#;
const DP1: &str = r#"<style:style style:name="dp1" style:family="drawing-page"/>"#;
const PL1: &str =
    r#"<style:page-layout style:name="PL1"><style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm"/></style:page-layout>"#;
const MASTER: &str = r#"<style:master-page style:name="Default" style:page-layout-name="PL1"/>"#;

fn flat_with(auto: &str, masters: &str, page: &str) -> Vec<u8> {
    let mut flat = Flat::of(&Drawing::a4());
    flat.meta.clear();
    flat.settings.clear();
    flat.fonts.clear();
    flat.styles.clear();
    flat.auto = if auto.is_empty() { String::new() } else { format!("<office:automatic-styles>{auto}</office:automatic-styles>") };
    flat.masters = if masters.is_empty() { String::new() } else { format!("<office:master-styles>{masters}</office:master-styles>") };
    flat.body = format!("<office:body><office:drawing>{page}</office:drawing></office:body>");
    flat.bytes()
}

fn saved_as_odg(what: &str, o: &Open) -> Document {
    let made = write_with(&o.doc, None, &WriteOptions::default());
    assert!(made.is_ok(), "{what}: saving the flat page as an .odg was refused: {}", made.as_ref().err().map_or_else(String::new, |e| e.to_string()));
    let made = made.unwrap_or_else(|e| panic!("{what}: {e}"));
    let (back, report) = read(&made.bytes, &Limits::default()).unwrap_or_else(|e| panic!("{what}: the saved .odg does not read: {e}"));
    assert_eq!(report.form, diacraft_odg::Form::Package, "{what}: the save made an .odg");
    back
}

fn node_words(node: &RawNode, out: &mut String) {
    match node {
        RawNode::Element(el) => {
            for child in &el.children {
                node_words(child, out);
            }
        }
        RawNode::Text(text) => out.push_str(text),
        _ => {}
    }
}

fn shape_words(shape: &diacraft_doc::Shape) -> String {
    let mut out = String::new();
    if let Some(text) = &shape.text {
        for part in &text.parts {
            match part {
                TextPart::Chars(chars) => out.push_str(chars),
                TextPart::Fld { text, .. } => out.push_str(text),
                _ => {}
            }
        }
    }
    out
}

fn shapes(doc: &Document) -> Vec<(String, [Option<f64>; 5], String)> {
    let page = doc.pages.get(0).expect("a page");
    page.shapes
        .iter()
        .map(|shape| {
            let number = |name: &str| shape.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(Value::number);
            (
                shape.name_u.as_deref().unwrap_or_default().to_owned(),
                [number("PinX"), number("PinY"), number("Width"), number("Height"), number("Angle")],
                shape_words(shape),
            )
        })
        .collect()
}

fn words(doc: &Document) -> String {
    let page = doc.pages.get(0).expect("a page");
    let mut out: String = page.shapes.iter().map(|shape| shape_words(shape)).collect();
    if let Some(odf) = page.ext.get().map(|data| &data.odf) {
        for placed in odf.kept.kept.iter() {
            node_words(&placed.node, &mut out);
        }
    }
    out
}

fn page_size(doc: &Document) -> (Option<f64>, Option<f64>) {
    let page = doc.pages.get(0).expect("a page");
    let number = |name: &str| page.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(Value::number);
    (number("PageWidth"), number("PageHeight"))
}

fn same_number(one: Option<f64>, other: Option<f64>) -> bool {
    match (one, other) {
        (None, None) => true,
        (Some(a), Some(b)) => (a - b).abs() <= 1e-9,
        _ => false,
    }
}

fn page_style(doc: &Document) -> (Option<String>, Option<String>, Option<String>) {
    let page = doc.pages.get(0).expect("a page");
    let odf = page.ext.get().map(|data| &data.odf);
    let attr = |name: &str| odf.and_then(|o| o.kept.raw.get(name)).map(str::to_owned);
    let drawing_style = odf.and_then(|o| o.drawing_page_style.as_ref()).and_then(|el| el.attrs.get("style:name")).map(str::to_owned);
    (attr("draw:style-name"), attr("draw:master-page-name"), drawing_style)
}

fn assert_same_visible(what: &str, before: &Document, after: &Document) {
    assert_eq!(before.pages.len(), after.pages.len(), "{what}: the pages");
    let (one, other) = (shapes(before), shapes(after));
    assert_eq!(one.len(), other.len(), "{what}: the shapes");
    for (at, (a, b)) in one.iter().zip(&other).enumerate() {
        assert_eq!(a.0, b.0, "{what}: the name of shape {at}");
        assert_eq!(a.2, b.2, "{what}: the words of shape {at}");
        for (cell, (x, y)) in a.1.iter().zip(&b.1).enumerate() {
            assert!(same_number(*x, *y), "{what}: frame cell {cell} of shape {at}: {x:?} is not {y:?}");
        }
    }
    assert_eq!(words(before), words(after), "{what}: the words");
    let (one, other) = (page_size(before), page_size(after));
    assert!(same_number(one.0, other.0) && same_number(one.1, other.1), "{what}: the page size {one:?} is not {other:?}");
    assert_eq!(page_style(before), page_style(after), "{what}: the page style");
}

#[test]
fn odg_package_a_flat_page_with_a_style_and_no_master_page_is_saved_as_odg() {
    for (what, attr, auto, expected) in
        [("a page style", r#" draw:style-name="dp1""#, DP1, Some("dp1")), ("an empty page style", r#" draw:style-name="""#, "", Some(""))]
    {
        let page = format!(r#"<draw:page draw:name="P"{attr}>{RECT}</draw:page>"#);
        let o = open_bytes(flat_with(auto, "", &page));
        assert_eq!(page_style(&o.doc).0.as_deref(), expected, "{what}: the flat page names it");
        let back = saved_as_odg(what, &o);
        assert_same_visible(what, &o.doc, &back);
        assert_eq!(words(&back), "A box", "{what}: the shape's words");
    }
}

#[test]
fn odg_package_a_flat_page_with_a_bare_text_box_and_no_master_page_is_saved_as_odg() {
    let page = format!(r#"<draw:page draw:name="P">{TEXT_BOX}</draw:page>"#);
    let o = open_bytes(flat_with("", "", &page));
    assert_eq!(words(&o.doc), "words", "the flat page holds the bare text box's words");
    let back = saved_as_odg("a bare text box", &o);
    assert_same_visible("a bare text box", &o.doc, &back);
    assert_eq!(words(&back), "words", "the words of the bare text box");
    assert_eq!(page_style(&back).0, None, "the page has no style");
}

#[test]
fn odg_package_a_flat_page_with_a_master_page_keeps_its_style_and_bare_text_box_when_saved_as_odg() {
    let styled = format!(r#"<draw:page draw:name="P" draw:style-name="dp1" draw:master-page-name="Default">{RECT}</draw:page>"#);
    let o = open_bytes(flat_with(&format!("{DP1}{PL1}"), MASTER, &styled));
    let back = saved_as_odg("a styled page with a master page", &o);
    assert_same_visible("a styled page with a master page", &o.doc, &back);
    assert_eq!(page_style(&back).0.as_deref(), Some("dp1"), "the styled page keeps its style");
    assert_eq!(page_style(&back).1.as_deref(), Some("Default"), "the styled page keeps its master page");

    let bare = format!(r#"<draw:page draw:name="P" draw:master-page-name="Default">{TEXT_BOX}</draw:page>"#);
    let o = open_bytes(flat_with(&format!("{DP1}{PL1}"), MASTER, &bare));
    let back = saved_as_odg("a bare text box page with a master page", &o);
    assert_same_visible("a bare text box page with a master page", &o.doc, &back);
    assert_eq!(page_style(&back).1.as_deref(), Some("Default"), "the bare page keeps its master page");
    assert_eq!(words(&back), "words", "the words of the bare text box");
}

#[test]
fn odg_package_an_unchanged_flat_page_keeps_its_bytes() {
    let cases = [
        ("a page style", flat_with(DP1, "", &format!(r#"<draw:page draw:name="P" draw:style-name="dp1">{RECT}</draw:page>"#))),
        ("a bare text box", flat_with("", "", &format!(r#"<draw:page draw:name="P">{TEXT_BOX}</draw:page>"#))),
        (
            "a styled page with a master page",
            flat_with(
                &format!("{DP1}{PL1}"),
                MASTER,
                &format!(r#"<draw:page draw:name="P" draw:style-name="dp1" draw:master-page-name="Default">{RECT}</draw:page>"#),
            ),
        ),
        (
            "a bare text box page with a master page",
            flat_with(&format!("{DP1}{PL1}"), MASTER, &format!(r#"<draw:page draw:name="P" draw:master-page-name="Default">{TEXT_BOX}</draw:page>"#)),
        ),
    ];
    for (what, bytes) in cases {
        let o = open_bytes(bytes.clone());
        let saved = write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default())
            .unwrap_or_else(|e| panic!("{what}: the flat save was refused: {e}"));
        assert!(!saved.edited, "{what}: no change");
        assert_eq!(saved.bytes, bytes, "{what}: the flat file is its own bytes");
    }
}
