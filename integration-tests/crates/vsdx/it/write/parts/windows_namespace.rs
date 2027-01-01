//! The root of the windows part names the namespace of the format, whatever the model holds it as. A drawing read from the XML format that came before VSDX holds its `Windows` with no namespace, and a `.diacraft` saved from
//! one holds it so for good; the program that opens a `.vsdx` with such a part refuses the whole file.
//!
//! Every input is built in code.

use std::sync::Arc;

use diacraft_doc::{Document, RawAttrs, RawElement, RawNode, Shape, VsdxHeld};
use diacraft_opc::xml::{self, El};
use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{NS_2012, PageSpec, Pkg, VIS, VsdxBuilder, shape};
use diacraft_vsdx::{Kind, OriginalBytes, Variant, WriteOptions, Written, write_with};

use crate::read_ok;

const WINDOWS_PART: &str = "/visio/windows.xml"; // brand-ok: a part name the format defines
const CT_WINDOWS: &str = "application/vnd.ms-visio.windows+xml"; // brand-ok: a content type the format defines
/// The number of the one page of a blank drawing.
const BLANK: u32 = 1;

/// The text of a windows part with no namespace, as the model writer made it for a drawing read from the XML format.
const FAULTY: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Windows><Window ID="0" WindowType="Drawing" ContainerType="Page" Page="0"><ShowGrid>1</ShowGrid></Window></Windows>"#;

/// A `Window` of the drawing for the page numbered `page`, as the reader of the XML format keeps one.
fn window(page: u32, grid: &str) -> RawElement {
    let id = page.to_string();
    let grid = RawElement { name: Arc::from("ShowGrid"), attrs: RawAttrs::new(), children: vec![RawNode::Text(Arc::from(grid))] };
    RawElement {
        name: Arc::from("Window"),
        attrs: RawAttrs::from_pairs([("ID", "0"), ("WindowType", "Drawing"), ("ContainerType", "Page"), ("Page", id.as_str())]),
        children: vec![RawNode::Element(grid)],
    }
}

/// A `Windows` element with `attrs`, holding the one window for the page numbered `page`.
fn windows(name: &str, attrs: &[(&str, &str)], page: u32) -> RawElement {
    RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children: vec![RawNode::Element(window(page, "1"))] }
}

/// `doc` with `element` as the windows part it holds.
fn holding(mut doc: Document, element: RawElement) -> Document {
    doc.vsdx = Some(Arc::new(VsdxHeld { windows: Some(Arc::new(element)), ..VsdxHeld::default() }));
    doc
}

fn write_new(doc: &Document, kind: Kind) -> Written {
    write_as(doc, Variant { kind, macro_enabled: false })
}

fn write_as(doc: &Document, variant: Variant) -> Written {
    let options = WriteOptions { variant: Some(variant), ..WriteOptions::default() };
    write_with(doc, None, &options).unwrap_or_else(|e| panic!("{e}"))
}

/// A save of `doc` into the file `original`, whose model as read is `base`.
fn save_into(original: &[u8], base: &Document, doc: &Document) -> Written {
    let bytes = OriginalBytes { bytes: original, baseline: Some(base) };
    write_with(doc, Some(&bytes), &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"))
}

fn part_bytes(package: &[u8], name: &str) -> Vec<u8> {
    let package = Package::read(package, &Limits::default()).unwrap();
    let found = package.parts().find(|part| part.eq_ignore_ascii_case(name)).unwrap_or_else(|| panic!("no part {name}")).to_owned();
    package.part(&found).expect("listed").to_vec()
}

fn windows_root(package: &[u8]) -> El {
    xml::parse(&part_bytes(package, WINDOWS_PART)).expect("windows.xml is XML")
}

/// `root` is a `Windows` in the namespace of the format, and no window of it was lost.
fn assert_namespaced(root: &El, windows_in_it: usize, what: &str) {
    assert!(root.is("Windows"), "{what}: {}", root.name);
    assert_eq!(root.attr("xmlns"), Some(NS_2012), "{what}: the root of the windows part names the format's namespace");
    assert_eq!(root.elements().count(), windows_in_it, "{what}");
}

/// A file of one or two pages with `part` as its windows part, as a release that wrote the fault made them.
fn a_file_with_windows_part(part: &str, pages: u32) -> Vec<u8> {
    let mut builder = VsdxBuilder::new();
    for id in 0..pages {
        builder = builder.page(PageSpec::new(id, &format!("Page-{}", id + 1)).shapes(&shape(1, "")));
    }
    let extra = Pkg::new().part(WINDOWS_PART.trim_start_matches('/'), CT_WINDOWS, part).rel(
        "/visio/document.xml", // brand-ok: a part name the format defines
        "rId77",
        &format!("{VIS}windows"),
        "windows.xml",
    );
    builder.with(extra).build()
}

/// `doc` with one shape more on its first page.
fn edited(doc: &Document) -> Document {
    let mut doc = doc.clone();
    let mut page = (**doc.pages.get(0).expect("a page")).clone();
    page.shapes.push(Arc::new(Shape::new(2)));
    doc.pages.set(0, Arc::new(page)).unwrap();
    doc
}

#[test]
fn a_windows_element_with_no_namespace_is_written_in_the_formats_namespace_by_every_type() {
    let doc = holding(Document::new_blank(), windows("Windows", &[], BLANK));
    for kind in [Kind::Drawing, Kind::Stencil, Kind::Template] {
        for macro_enabled in [false, true] {
            let variant = Variant { kind, macro_enabled };
            let root = windows_root(&write_as(&doc, variant).bytes);
            assert_namespaced(&root, 1, &format!("{variant:?}"));
            assert_eq!(root.elements().next().and_then(|w| w.attr("Page")), Some("1"), "{variant:?}: the window is as it was");
        }
    }
}

#[test]
fn an_empty_namespace_counts_as_none() {
    let doc = holding(Document::new_blank(), windows("Windows", &[("xmlns", "")], BLANK));
    assert_namespaced(&windows_root(&write_new(&doc, Kind::Drawing).bytes), 1, "xmlns empty");
}

#[test]
fn a_root_that_names_its_namespace_keeps_its_attributes() {
    let as_read = [("xmlns", NS_2012), ("ClientWidth", "640")];
    let doc = holding(Document::new_blank(), windows("Windows", &as_read, BLANK));
    let root = windows_root(&write_new(&doc, Kind::Drawing).bytes);
    let found: Vec<(&str, &str)> = root.attrs.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    assert_eq!(found, as_read, "nothing is added to a root that has its namespace");
}

#[test]
fn a_second_save_with_no_edit_writes_the_same_bytes() {
    let doc = holding(Document::new_blank(), windows("Windows", &[], BLANK));
    let first = write_new(&doc, Kind::Drawing);
    // The window holds the drawing as it was, whether the caller keeps the model it saved or the one it was handed back.
    for held in [&doc, &first.document] {
        let second = save_into(&first.bytes, &first.document, held);
        assert_eq!(second.bytes, first.bytes, "a save with no edit is the same bytes");
    }
}

#[test]
fn a_page_taken_out_takes_its_window_and_the_part_stays_in_the_namespace() {
    let mut doc = Document::new_blank();
    let mut page = (**doc.pages.get(0).expect("a page")).clone();
    page.id = 2;
    page.name = Arc::from("Second");
    doc.pages.push(Arc::new(page));
    let doc = holding(doc, windows("Windows", &[], 2));
    let first = write_new(&doc, Kind::Drawing);
    assert_namespaced(&windows_root(&first.bytes), 1, "before the page is taken out");

    let mut fewer = first.document.clone();
    fewer.pages.remove(1).unwrap();
    let saved = save_into(&first.bytes, &first.document, &fewer);
    let root = windows_root(&saved.bytes);
    assert_eq!(root.attr("xmlns"), Some(NS_2012));
    assert!(root.elements().all(|window| window.attr("Page") != Some("2")), "no window names the page that went");

    // And from the model alone, which holds the element with no namespace.
    let mut fewer = doc.clone();
    fewer.pages.remove(1).unwrap();
    let written = write_new(&fewer, Kind::Drawing);
    assert_eq!(windows_root(&written.bytes).attr("xmlns"), Some(NS_2012));
}

#[test]
fn a_file_saved_with_the_fault_is_mended_by_a_save_after_an_edit() {
    let original = a_file_with_windows_part(FAULTY, 1);
    let (doc, _) = read_ok(&original);

    let unedited = save_into(&original, &doc, &doc);
    assert_eq!(part_bytes(&unedited.bytes, WINDOWS_PART), FAULTY.as_bytes(), "a save with no edit keeps the file's own bytes");
    assert!(unedited.rewritten.iter().all(|part| !part.eq_ignore_ascii_case(WINDOWS_PART)), "{:?}", unedited.rewritten);

    let saved = save_into(&original, &doc, &edited(&doc));
    assert_namespaced(&windows_root(&saved.bytes), 1, "after an edit");
    assert!(saved.rewritten.iter().any(|part| part.eq_ignore_ascii_case(WINDOWS_PART)), "{:?}", saved.rewritten);
    // The bytes before the root, the declaration, stay.
    assert!(part_bytes(&saved.bytes, WINDOWS_PART).starts_with(br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#));
}

#[test]
fn a_file_saved_with_the_fault_is_mended_when_a_page_is_taken_out_of_it() {
    let original = a_file_with_windows_part(FAULTY, 2);
    let (doc, _) = read_ok(&original);
    let mut fewer = doc.clone();
    fewer.pages.remove(1).unwrap();
    let saved = save_into(&original, &doc, &fewer);
    assert_namespaced(&windows_root(&saved.bytes), 1, "the page the window names stays");
}

#[test]
fn a_part_that_names_its_namespace_keeps_its_bytes_through_a_save_after_an_edit() {
    let prefixed = concat!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#,
        r#"<v:Windows xmlns:v="http://schemas.microsoft.com/office/vi"#,
        r#"sio/2012/main"><v:Window ID="0" WindowType="Drawing" ContainerType="Page" Page="0"/></v:Windows>"#
    );
    let default = concat!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Windows xmlns="http://schemas.microsoft.com/office/vi"#,
        r#"sio/2012/main"  ClientWidth='640'><Window ID="0" WindowType="Drawing" ContainerType="Page" Page="0"/></Windows>"#
    );
    for part in [prefixed, default] {
        let original = a_file_with_windows_part(part, 1);
        let (doc, _) = read_ok(&original);
        let saved = save_into(&original, &doc, &edited(&doc));
        assert_eq!(part_bytes(&saved.bytes, WINDOWS_PART), part.as_bytes(), "{part}");
    }
}

#[test]
fn the_windows_part_a_file_gains_is_in_the_formats_namespace() {
    let original = VsdxBuilder::new().page(PageSpec::new(0, "Page-1").shapes(&shape(1, ""))).build();
    let (doc, _) = read_ok(&original);
    let off = RawElement { name: Arc::from("Windows"), attrs: RawAttrs::new(), children: vec![RawNode::Element(window(0, "0"))] };
    let wanted = holding(doc.clone(), off);
    let saved = save_into(&original, &doc, &wanted);
    assert_eq!(windows_root(&saved.bytes).attr("xmlns"), Some(NS_2012));
}
