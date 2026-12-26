use std::sync::Arc;

use diacraft_doc::print_header_footer::HeaderFooterEdit;
use diacraft_doc::{Cell, CellName, ColorEntry, Document, Master, RawAttrs, RawElement, RawNode, Style, Theme, Value};

use super::*;

/// A change of the drawing, and the words its refusal names it by.
type Named = (fn(&mut Document), &'static str);

fn element(name: &str) -> RawNode {
    RawNode::Element(RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs([("k", "v")]), children: Vec::new() })
}

fn set_cell(doc: &mut Document, name: &str, value: &str) {
    Arc::make_mut(&mut doc.sheet).cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
}

fn add_theme(doc: &mut Document) {
    doc.themes.push(Arc::new(Theme { part: Arc::from("theme/theme1.xml"), bytes: Arc::from(b"<a:theme/>".to_vec()), ..Theme::default() }));
}

fn add_style(doc: &mut Document) {
    doc.styles.push(Arc::new(Style { id: 90, name: Some(Arc::from("Look")), ..Style::default() }));
}

fn print_a_header(doc: &mut Document) {
    let mut edit = HeaderFooterEdit::default();
    edit.text[0][0] = Some("Sheet 1".to_owned());
    assert!(doc.edit_print_header_footer(&edit));
}

/// Whether a flat save takes `doc` for a drawing whose own fields are the file's.
fn flat_same(doc: &Document, base: &Document) -> bool {
    document_same(doc, base, true, &[], &mut 0, false)
}

#[test]
fn a_refusal_of_a_package_names_what_the_comparison_reads_though_the_title_changed_too() {
    let base = Document::empty();
    let mut doc = base.clone();
    doc.title = Arc::from("Another");
    doc.passthrough.push(0, diacraft_doc::RawNode::Text(Arc::from("x")));
    assert_eq!(document_difference(&doc, &base, false), "a change of the document's own fields (the elements of its root)");
}

#[test]
fn a_refusal_of_a_flat_drawing_names_what_the_file_has_no_place_for() {
    let cases: [Named; 8] = [
        (|doc| doc.version = doc.version.wrapping_add(1), "its version"),
        (|doc| doc.masters.push(Arc::new(Master { id: 7, ..Master::default() })), "its masters"),
        (add_theme, "a theme"),
        (|doc| Arc::make_mut(&mut doc.colors).push(ColorEntry { ix: 24, rgb: Arc::from("#112233") }), "the color table"),
        (|doc| set_cell(doc, "Tag", "a cell"), "the drawing's own cells"),
        (|doc| doc.passthrough.push(0, element("Elsewhere")), "the elements of its root"),
        (|doc| doc.set_snap_words(&diacraft_doc::SnapWords { glue: Some(Arc::from("9")), ..doc.snap_words() }), "the Snap & Glue settings"),
        (add_style, "a style sheet"),
    ];
    let base = Document::empty();
    for (change, name) in cases {
        let mut doc = base.clone();
        change(&mut doc);
        assert!(!flat_same(&doc, &base), "{name}");
        assert_eq!(document_difference(&doc, &base, true), format!("a change of the document's own fields ({name})"));
    }
}

/// The header and footer go into the element of what a flat drawing keeps of DiaCraft's document file, whose own writer compares them.
#[test]
fn a_print_header_is_no_difference_of_the_fields_a_save_refuses() {
    let base = Document::empty();
    let mut doc = base.clone();
    print_a_header(&mut doc);
    assert!(flat_same(&doc, &base));
    assert!(document_same(&doc, &base, false, &[], &mut 0, false), "a package's document file holds them too");
}

#[test]
fn a_flat_refusal_names_the_master_before_the_theme_and_the_theme_before_the_style_sheet_it_brings() {
    let base = Document::empty();
    let mut doc = base.clone();
    add_style(&mut doc);
    add_theme(&mut doc);
    assert!(document_difference(&doc, &base, true).contains("(a theme)"));
    doc.masters.push(Arc::new(Master { id: 7, ..Master::default() }));
    assert!(document_difference(&doc, &base, true).contains("(its masters)"));
}

#[test]
fn a_title_and_a_property_are_written_and_no_difference_of_the_fields_a_save_refuses() {
    let base = Document::empty();
    for flat in [false, true] {
        let mut titled = base.clone();
        titled.title = Arc::from("Plan");
        let mut described = base.clone();
        Arc::make_mut(&mut described.props).manager = Some(Arc::from("M. Lead"));
        for doc in [&titled, &described] {
            assert!(document_same(doc, &base, flat, &[], &mut 0, false), "flat {flat}");
            assert!(metadata_differs(doc, &base, flat), "flat {flat}");
        }
        assert!(!metadata_differs(&base, &base.clone(), flat), "flat {flat}");
    }
}

/// A flat drawing has nowhere to keep a field that `office:meta` does not have: to compare it would make every save an edit.
#[test]
fn a_property_a_flat_file_cannot_say_is_no_edit_of_it() {
    let base = Document::empty();
    let mut doc = base.clone();
    let props = Arc::make_mut(&mut doc.props);
    props.hyperlink_base = Some(Arc::from("https://example.com/"));
    props.company = Some(Arc::from(""));
    props.modified = Some(Arc::from("2031-04-05T06:07:08Z"));
    assert!(!metadata_differs(&doc, &base, true));
    assert!(metadata_differs(&doc, &base, false), "a package's document file holds them");
}

#[test]
fn the_language_cell_is_no_difference_when_the_language_property_gives_it_back() {
    let base = Document::empty();
    let mut doc = base.clone();
    set_cell(&mut doc, "DocLangID", "pt-BR");
    assert!(!flat_same(&doc, &base), "a cell alone, which no field of the file says");
    Arc::make_mut(&mut doc.props).language = Some(Arc::from("pt-BR"));
    assert!(flat_same(&doc, &base), "dc:language gives the cell back");
    set_cell(&mut doc, "DocLangID", "de-DE");
    assert!(!flat_same(&doc, &base), "the file would say another language than the cell");
    // Taken back: the file said a language that the drawing says no more.
    let mut said = base.clone();
    set_cell(&mut said, "DocLangID", "pt-BR");
    Arc::make_mut(&mut said.props).language = Some(Arc::from("pt-BR"));
    assert!(flat_same(&base, &said));
    set_cell(&mut doc, "DocLangID", "pt-BR");
    set_cell(&mut doc, "Tag", "a cell");
    assert!(!flat_same(&doc, &base), "another cell beside it");
}
