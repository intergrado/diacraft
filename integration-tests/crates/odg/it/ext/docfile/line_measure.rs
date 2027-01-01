//! By what a drawing measures its lines, as its files say it: a drawing of another program by the font, one of DiaCraft's own by the size of
//! the letters, whatever is saved over them.

use std::sync::Arc;

use diacraft_doc::{Document, LineMeasure};
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use super::a_master;
use crate::ext::docfile_cost::{file_of, package_with};
use crate::package::flat_write::{save, text_of, three};
use crate::read::read_costs_b::saved_by_0_2_8;
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, drawing_of, has_part, move_by, open, open_bytes, part, real};

const PATH: &str = "DiaCraft/document.xml";
const MARK: &str = r#" line-height="font""#;

/// The drawing after its first shape is moved and it is saved over its file.
fn moved_and_saved(mut o: Open) -> Open {
    let id = o.doc.pages.get(0).and_then(|page| page.shapes.iter().next()).map(|shape| shape.id).expect("a shape");
    move_by(&mut o.doc, 0, id, 0.5, 0.0);
    saved(&o)
}

fn saved(o: &Open) -> Open {
    let done = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert!(done.edited);
    open_bytes(done.bytes)
}

/// The start tag of the root of the document file.
fn root_tag(bytes: &[u8]) -> String {
    let text = part(bytes, PATH);
    let from = text.find("<diacraft:document").expect("the root");
    text[from..].split_inclusive('>').next().expect("its start tag").to_owned()
}

#[test]
fn a_drawing_of_another_program_is_measured_by_the_font_and_no_edit_makes_it_a_document_file() {
    let o = open(&drawing_of(2));
    assert_eq!(o.doc.line_measure, LineMeasure::Font);
    let again = moved_and_saved(o);
    assert!(!has_part(&again.bytes, PATH), "nothing to say makes no file");
    assert_eq!(again.doc.line_measure, LineMeasure::Font);
}

#[test]
fn a_document_file_made_for_another_reason_says_the_font_too() {
    let mut o = open(&drawing_of(2));
    o.doc.masters.push(Arc::new(a_master(7)));
    let o = saved(&o);
    assert!(root_tag(&o.bytes).contains(r#" version="2""#) && root_tag(&o.bytes).contains(MARK), "{}", root_tag(&o.bytes));
    assert_eq!((o.doc.line_measure, o.doc.masters.len()), (LineMeasure::Font, 1));
    // The mark stays with the file, and goes with it.
    let mut o = moved_and_saved(o);
    assert!(root_tag(&o.bytes).contains(MARK));
    o.doc.masters = diacraft_doc::SharedVec::new();
    let o = saved(&o);
    assert!(!has_part(&o.bytes, PATH));
    assert_eq!(o.doc.line_measure, LineMeasure::Font);
}

#[test]
fn a_document_file_that_does_not_say_the_font_measures_by_the_size() {
    let said = |word: &str| file_of("").replace(r#" version="2""#, &format!(r#" version="2"{word}"#));
    for file in [
        file_of(""),
        said(r#" line-height="size""#),
        said(r#" line-height="""#),
        said(r#" x:line-height="font" xmlns:x="urn:x""#),
        "no XML".to_owned(),
    ] {
        assert_eq!(open_bytes(package_with(&file)).doc.line_measure, LineMeasure::Size, "{file}");
    }
    assert_eq!(open_bytes(package_with(&said(MARK))).doc.line_measure, LineMeasure::Font);
}

#[test]
fn a_drawing_measured_by_the_size_is_never_left_without_a_document_file() {
    let mut o = open_bytes(package_with(&file_of("")));
    o.doc.masters.push(Arc::new(a_master(7)));
    let mut o = saved(&o);
    assert!(!root_tag(&o.bytes).contains("line-height"));
    o.doc.masters = diacraft_doc::SharedVec::new();
    let o = saved(&o);
    assert!(!root_tag(&o.bytes).contains("line-height") && root_tag(&o.bytes).ends_with("/>"), "{}", part(&o.bytes, PATH));
    assert_eq!(o.doc.line_measure, LineMeasure::Size);
}

#[test]
fn a_drawing_saved_by_an_earlier_release_is_measured_by_the_size_and_stays_so() {
    let o = open_bytes(saved_by_0_2_8());
    assert_eq!(o.doc.line_measure, LineMeasure::Size);
    let again = moved_and_saved(o);
    assert!(!root_tag(&again.bytes).contains("line-height"));
    assert_eq!(again.doc.line_measure, LineMeasure::Size);
}

#[test]
fn a_drawing_written_anew_reads_back_with_the_measure_it_has() {
    // One that has nothing else to say, as one imported from another format has.
    let plain = Document { line_measure: LineMeasure::Size, ..open(&Drawing::a4().page("")).doc };
    for (doc, has_file) in [(plain.clone(), true), (Document { line_measure: LineMeasure::Font, ..plain }, false)] {
        let bytes = write_with(&doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("not written: {e}")).bytes;
        let back = read(&bytes, &Limits::default()).unwrap().0;
        assert_eq!(back.line_measure, doc.line_measure);
        if has_file {
            assert!(!root_tag(&bytes).contains("line-height"));
        } else if has_part(&bytes, PATH) {
            assert!(root_tag(&bytes).contains(MARK));
        }
    }
}

#[test]
fn a_flat_drawing_is_measured_by_the_font_and_says_nothing_of_it() {
    let mut o = open_bytes(three().bytes());
    assert_eq!(o.doc.line_measure, LineMeasure::Font);
    Arc::make_mut(&mut o.doc.shape_data_sets).version = Some(Arc::from("11.0"));
    let done = save(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let text = text_of(&done.bytes);
    assert!(text.contains("<diacraft:document") && !text.contains("line-height=\"font\""), "{text}");
    assert_eq!(open_bytes(done.bytes).doc.line_measure, LineMeasure::Font);
}
