//! What a save does with the list of published pages of the document part when a page is taken out.

use std::sync::Arc;

use diacraft_doc::{Document, RawAttrs, RawNode, SnapWords};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, shape};
use diacraft_vsdx::{OriginalBytes, WriteOptions, write_with};

use crate::read_ok;
use crate::write::model::model_writer::{DOC, parts, text_of};

/// A drawing of the pages `ids`, whose document part lists the pages `published` as published ones.
fn drawing(ids: &[u32], published: &[u32]) -> Vec<u8> {
    let rows: String = published.iter().map(|id| format!("<PublishedPage ID=\"{id}\"/>")).collect();
    let mut builder = VsdxBuilder::new().document_extra(&format!("<PublishSettings>{rows}<RefreshableData ID=\"3\"/></PublishSettings>"));
    for id in ids {
        builder = builder.page(PageSpec::new(*id, &format!("P{id}")).shapes(&shape(1, &cell("PinX", "1"))));
    }
    builder.build()
}

#[test]
fn a_page_taken_out_is_taken_out_of_the_published_pages() {
    let original = drawing(&[1, 2], &[1, 2]);
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    edited.pages.remove(1).unwrap();
    let saved = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    let model_saved = write_with(&edited, None, &WriteOptions::default()).unwrap();
    for (writer, written) in [("the save into the file", &saved), ("the model writer", &model_saved)] {
        let text = text_of(&written.bytes, DOC);
        assert!(text.contains("<PublishedPage ID=\"1\"/>"), "{writer} keeps the page that stays: {text}");
        assert!(!text.contains("<PublishedPage ID=\"2\"/>"), "{writer} keeps a row of a page that went: {text}");
        assert!(text.contains("<RefreshableData ID=\"3\"/>"), "{writer} keeps the rest of the list: {text}");
    }
}

#[test]
fn a_page_taken_out_that_no_published_page_names_leaves_the_document_part_as_it_was() {
    let original = drawing(&[1, 2], &[1]);
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    edited.pages.remove(1).unwrap();
    let written = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    assert_eq!(parts(&written.bytes).get(DOC), parts(&original).get(DOC));
}

#[test]
fn a_page_taken_out_that_no_published_page_names_leaves_a_change_of_the_words_patched_byte_for_byte() {
    let settings = r#"<DocumentSettings TopPage="0"><GlueSettings>9</GlueSettings><SnapSettings>3</SnapSettings></DocumentSettings>"#;
    let page = |id: u32| PageSpec::new(id, &format!("P{id}")).shapes(&shape(1, &cell("PinX", "1")));
    let original = VsdxBuilder::new()
        .document_extra(settings)
        .document_extra(r#"<PublishSettings><PublishedPage ID="1"/></PublishSettings>"#)
        .page(page(1))
        .page(page(2))
        .build();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    edited.pages.remove(1).unwrap();
    edited.set_snap_words(&SnapWords { snap: Some(Arc::from("2")), ..doc.snap_words() });
    let written = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    let expected = text_of(&original, DOC).replace("<SnapSettings>3</SnapSettings>", "<SnapSettings>2</SnapSettings>");
    assert_eq!(text_of(&written.bytes, DOC), expected, "only the word moved");
}

/// Changes an unknown element of the document that is no published page: the `ID` of the `RefreshableData`.
fn change_an_unknown_element(doc: &mut Document, id: &str) {
    let settings = doc.passthrough.nodes_mut().iter_mut().find_map(|placed| match &mut placed.node {
        RawNode::Element(el) if &*el.name == "PublishSettings" => Some(el),
        _ => None,
    });
    let data = settings.unwrap().children.iter_mut().find_map(|node| match node {
        RawNode::Element(el) if &*el.name == "RefreshableData" => Some(el),
        _ => None,
    });
    data.unwrap().attrs = RawAttrs::from_pairs([("ID", id)]);
}

/// The list of published pages of the document part.
fn published(bytes: &[u8]) -> String {
    let text = text_of(bytes, DOC);
    let start = text.find("<PublishSettings>").expect("the list");
    text[start..].split_inclusive("</PublishSettings>").next().unwrap_or_default().to_owned()
}

#[test]
fn a_page_taken_out_stays_out_of_the_published_pages_when_another_unknown_element_changes() {
    // Page 9 is named by the file and is no page of it: that row is the file's own and stays.
    let original = drawing(&[1, 2], &[1, 2, 9]);
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    edited.pages.remove(1).unwrap();
    change_an_unknown_element(&mut edited, "4");
    let save = |doc: &Document, bytes: &[u8], baseline: &Document| {
        write_with(doc, Some(&OriginalBytes { bytes, baseline: Some(baseline) }), &WriteOptions::default()).unwrap()
    };
    let first = save(&edited, &original, &doc);
    let list =
        |id: &str| format!("<PublishSettings><PublishedPage ID=\"1\"/><PublishedPage ID=\"9\"/><RefreshableData ID=\"{id}\"/></PublishSettings>");
    assert_eq!(published(&first.bytes), list("4"));
    // The drawing of the session still holds the row, and the next save that writes the unknown elements does not put it back.
    change_an_unknown_element(&mut edited, "5");
    let second = save(&edited, &first.bytes, &first.document);
    assert_eq!(published(&second.bytes), list("5"));
    // The page taken back is a page again, and its row with it.
    let mut undone = doc.clone();
    change_an_unknown_element(&mut undone, "6");
    let third = save(&undone, &second.bytes, &second.document);
    assert_eq!(published(&third.bytes).matches("<PublishedPage").count(), 3);
    // The writer of a whole new file leaves the row out too.
    let made = write_with(&edited, None, &WriteOptions::default()).unwrap();
    assert!(!published(&made.bytes).contains("<PublishedPage ID=\"2\"/>"), "{}", published(&made.bytes));
}
