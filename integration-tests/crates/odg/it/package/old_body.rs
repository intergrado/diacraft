//! **A drawing whose body is `office:graphics`**, as LibreOffice 3.4 wrote it: read as `office:drawing`, in a package and in a flat file, and a save writes
//! `office:drawing` under the prefix the file has, with the element's attributes and declarations as they were.

use std::sync::Arc;

use diacraft_doc::{Document, Page};
use diacraft_odg::{Limits, OriginalPackage, ReadReport, WriteOptions, Written, compare_content, read, write_with};

use crate::package::flat::Flat;
use crate::support::build::{DRAWING, NS, package, replace};
use crate::support::drawing::{Drawing, without_package};
use crate::write::plan::write_core::{drawing_of, move_by, num_of, part};

/// The pages of `d`'s content part with the body called `office:graphics`.
fn old_content(d: &Drawing) -> String {
    d.content_xml().replace("office:drawing", "office:graphics")
}

/// `d`'s package with `content` for its content part.
fn package_of(d: &Drawing, content: &str) -> Vec<u8> {
    package(DRAWING, replace(d.files(), "content.xml", content.as_bytes().to_vec()))
}

/// `d`'s package with the body called `office:graphics`.
fn old(d: &Drawing) -> Vec<u8> {
    package_of(d, &old_content(d))
}

fn old_flat(d: &Drawing) -> Vec<u8> {
    let mut flat = Flat::of(d);
    flat.body = flat.body.replace("office:drawing", "office:graphics");
    flat.bytes()
}

fn opened(bytes: &[u8]) -> (Document, ReadReport) {
    read(bytes, &Limits::default()).unwrap_or_else(|e| panic!("the drawing did not read: {} ({e})", e.class()))
}

fn saved_with(bytes: &[u8], index: &ReadReport, doc: &Document) -> Written {
    write_with(doc, Some(&OriginalPackage { bytes, index: &index.index }), &WriteOptions::default()).unwrap_or_else(|e| panic!("not saved: {e}"))
}

/// The save of the file in `bytes` after `edit`.
fn saved(bytes: &[u8], edit: impl FnOnce(&mut Document)) -> Written {
    let (mut doc, report) = opened(bytes);
    edit(&mut doc);
    saved_with(bytes, &report, &doc)
}

/// The text of the drawing that a save made: the content part of a package, or a flat file whole.
fn text_of(bytes: &[u8]) -> String {
    if diacraft_odg::Form::of(bytes) == diacraft_odg::Form::Flat { String::from_utf8(bytes.to_vec()).unwrap() } else { part(bytes, "content.xml") }
}

/// That `made` names its body `drawing` once and `graphics` nowhere, and reads again with the drawing that was saved.
fn assert_written_as_a_drawing(made: &[u8], wanted: &Document) {
    let text = text_of(made);
    assert_eq!(text.matches("<office:drawing").count(), 1, "one body: {text}");
    assert_eq!(text.matches("</office:drawing>").count(), 1, "one end of the body: {text}");
    assert!(!text.contains(":graphics"), "{text}");
    let (again, _) = opened(made);
    assert_eq!(shapes_of(&again), shapes_of(wanted), "the same shapes");
}

/// Each page's shapes, by name and place: what a save must not change.
fn shapes_of(doc: &Document) -> Vec<Vec<(String, f64, f64)>> {
    let place = |s: &diacraft_doc::Shape| (s.name.as_deref().unwrap_or_default().to_owned(), num_of(s, "PinX"), num_of(s, "PinY"));
    doc.pages.iter().map(|p| p.shapes.iter().map(|s| place(s)).collect()).collect()
}

fn move_first(doc: &mut Document) {
    move_by(doc, 0, 1, 1.0, 0.5);
}

/// A page as the program adds one: it takes the setup of the first page.
fn add_a_page(doc: &mut Document) {
    let id = doc.pages.iter().map(|p| p.id).max().unwrap_or(0) + 1;
    let mut page = Page::new(id, "Page-2");
    page.sheet = Arc::clone(&doc.pages.get(0).unwrap().sheet);
    doc.pages.push(Arc::new(page));
}

#[test]
fn a_body_named_graphics_is_read_as_a_drawing_in_a_package_and_in_a_flat_file() {
    let d = drawing_of(2);
    for (what, bytes, plain) in [("package", old(&d), d.bytes()), ("flat", old_flat(&d), Flat::of(&d).bytes())] {
        let (doc, _) = opened(&bytes);
        let (wanted, _) = opened(&plain);
        assert_eq!(shapes_of(&doc), shapes_of(&wanted), "{what}");
        assert_eq!(without_package(&doc), without_package(&wanted), "{what}");
    }
}

#[test]
fn a_save_with_no_edit_writes_office_drawing_and_keeps_the_rest() {
    let d = drawing_of(2);
    for (what, bytes) in [("package", old(&d)), ("flat", old_flat(&d))] {
        let (doc, report) = opened(&bytes);
        let made = saved_with(&bytes, &report, &doc);
        assert_written_as_a_drawing(&made.bytes, &doc);
        assert!(!made.edited, "{what}: a name is no edit");
        assert!(compare_content(&bytes, &made.bytes, &Limits::default()).unwrap().same(), "{what}: the content is the same");
        // The index of the save goes with the file that it made.
        let next = write_with(&doc, Some(&OriginalPackage { bytes: &made.bytes, index: &made.index }), &WriteOptions::default()).unwrap();
        assert_eq!(next.bytes, made.bytes, "{what}: the next save is the same file");
    }
}

#[test]
fn a_save_after_a_move_writes_office_drawing() {
    let d = drawing_of(2);
    for bytes in [old(&d), old_flat(&d)] {
        let (mut doc, report) = opened(&bytes);
        let before = shapes_of(&doc);
        move_first(&mut doc);
        let made = saved_with(&bytes, &report, &doc);
        assert!(made.edited);
        assert_written_as_a_drawing(&made.bytes, &doc);
        assert_ne!(shapes_of(&opened(&made.bytes).0), before, "the shape moved");
    }
}

#[test]
fn a_save_after_a_page_is_added_writes_office_drawing() {
    // A flat drawing takes no new page.
    let bytes = old(&drawing_of(2));
    let (mut doc, report) = opened(&bytes);
    add_a_page(&mut doc);
    let made = saved_with(&bytes, &report, &doc);
    assert_written_as_a_drawing(&made.bytes, &doc);
    assert_eq!(opened(&made.bytes).0.pages.len(), 2);
}

#[test]
fn the_body_keeps_its_prefix_its_attributes_and_its_declarations() {
    let d = drawing_of(1);
    let office = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";
    let pages = d.pages.clone();
    let content = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document-content {NS} xmlns:o=\"{office}\" office:version=\"1.2\">\n <o:body>\n  \
         <o:graphics xmlns:ex=\"urn:example:ex\" ex:kept=\"yes\">{pages}</o:graphics>\n </o:body>\n</office:document-content>\n"
    );
    let bytes = package_of(&d, &content);
    for edit in [(|_| {}) as fn(&mut Document), move_first] {
        let made = saved(&bytes, edit);
        let text = text_of(&made.bytes);
        assert!(text.contains("<o:drawing xmlns:ex=\"urn:example:ex\" ex:kept=\"yes\">"), "{text}");
        assert!(text.contains("</o:drawing>\n </o:body>"), "{text}");
        assert!(!text.contains(":graphics"), "{text}");
        assert_eq!(opened(&made.bytes).0.pages.get(0).unwrap().shapes.len(), 1);
    }
}

#[test]
fn an_empty_body_named_graphics_is_saved_as_an_empty_drawing() {
    let d = Drawing::a4();
    let content = d.content_xml().replace("<office:drawing></office:drawing>", "<office:graphics/>");
    assert!(content.contains("<office:graphics/>"), "{content}");
    let bytes = package_of(&d, &content);
    let made = saved(&bytes, |_| {});
    let text = text_of(&made.bytes);
    assert!(text.contains("<office:drawing/>") && !text.contains(":graphics"), "{text}");
    assert!(opened(&made.bytes).0.pages.is_empty());
}

/// Two bodies of one kind are read, the pages of each after the other; a body of each kind is the same.
#[test]
fn a_body_of_each_name_is_read_as_two_drawings_are() {
    let d = drawing_of(1);
    let content = old_content(&d)
        .replace("</office:graphics>", &format!("</office:graphics><office:drawing>{}</office:drawing>", d.pages.replace("page1", "page2")));
    let bytes = package_of(&d, &content);
    let (doc, report) = opened(&bytes);
    assert_eq!(doc.pages.len(), 2);
    let made = saved_with(&bytes, &report, &doc);
    let text = text_of(&made.bytes);
    assert!(!text.contains(":graphics") && text.matches("<office:drawing>").count() == 2, "{text}");
}
