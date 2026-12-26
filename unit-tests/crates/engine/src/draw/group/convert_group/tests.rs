use std::path::Path;
use std::sync::Arc;

use diacraft_doc::{ForeignData, Media, RowKey};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::embedded_documents::{document_part, documents, object, package_type, picture_part};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell};
use serde_json::json;

use crate::{Session, memfs};

/// The SVG the picture shows: one red square, which the reader converts.
const SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><rect x="1" y="1" width="2" height="2" fill="red"/></svg>"#;

/// Files in memory for this thread, until the test ends, even by a failure.
struct InMemory;

impl InMemory {
    fn on() -> InMemory {
        memfs::use_on_this_thread(true);
        InMemory
    }
}

impl Drop for InMemory {
    fn drop(&mut self) {
        memfs::use_on_this_thread(false);
    }
}

/// A page holding the picture `Picture`, 5 by 5, with `rows` Shape Data rows.
fn picture_with(rows: u32) -> diacraft_doc::Document {
    let mut picture =
        ShapeBuilder::new(100).named("Picture", "Picture").cell("PinX", "2.5").cell("PinY", "2.5").cell("Width", "5").cell("Height", "5").foreign(
            ForeignData {
                picture: Some(Arc::new(Media {
                    part: Arc::from("/visio/media/image1.svg"),
                    content_type: Arc::from("image/svg+xml"),
                    bytes: Arc::from(SVG),
                })),
                ..ForeignData::default()
            },
        );
    for ix in 0..rows {
        picture = picture.row_cell("Property", None, RowKey::Ix(ix), "Value", "x");
    }
    DocBuilder::new().page(1, PageBuilder::new().shape(picture)).build()
}

/// A picture with more Shape Data rows than a group carries is refused in words that name the picture and the most, and the drawing is as it was.
#[test]
fn a_picture_with_more_shape_data_rows_than_the_group_carries_is_refused_in_words() {
    let mut s = Session::new();
    s.replace_document("test", picture_with(1_025)).unwrap();
    let before = s.document().unwrap().clone();
    let refused = s.execute("shape.convert_to_group", &json!({"ids": [100]})).unwrap_err().to_string();
    assert!(refused.contains("Picture"), "{refused}");
    assert!(refused.contains("1024"), "{refused}");
    assert_eq!(s.document().unwrap(), &before, "the drawing is as it was");
}

/// Two objects whose relationship `Id`s differ only in case are two leads: converting one lets its part go and keeps the other's.
#[test]
fn converting_an_object_leaves_the_part_of_another_whose_id_differs_only_in_case() {
    let _mem = InMemory::on();
    let kind = package_type();
    let page = PageSpec::new(1, "Page-1")
        .sheet(&format!("{}{}", cell("PageWidth", "11"), cell("PageHeight", "8.5")))
        .shapes(&format!("{}{}", object(5, "rId1"), object(6, "RID1")))
        .rel("rId1", &kind, "../embeddings/document1.docx")
        .rel("RID1", &kind, "../embeddings/document2.docx");
    let bytes = VsdxBuilder::new().page(page).with(documents()).build();
    let path = "/web/case-ids.vsdx";
    memfs::put(Path::new(path), bytes, memfs::Keep::Once).unwrap();
    let mut s = Session::isolated();
    s.execute("file.open", &json!({"path": path})).unwrap();
    s.execute("shape.convert_to_group", &json!({"ids": [5]})).unwrap();
    let doc = s.document().unwrap();
    let held = doc.vsdx.as_ref().unwrap();
    let page = doc.pages.get(0).and_then(|page| page.part_name.as_deref()).expect("the page part");
    assert!(!held.rels.iter().any(|row| row.source.as_ref() == page && &*row.id == "rId1"), "the converted object's lead is gone");
    assert!(held.rels.iter().any(|row| row.source.as_ref() == page && &*row.id == "RID1"), "the other object's lead stays");
    let has = |name: &str| doc.parts.iter().any(|part| part.name.as_ref() == name);
    assert!(!has(&document_part(1)), "the converted object's document goes");
    // The picture that stands for an object is held by the shape that shows it, and is no part beside it.
    let shown = |name: &str| {
        let mut pictures = doc.pages.iter().flat_map(|page| page.shapes.walk()).filter_map(|(shape, _)| shape.foreign.as_ref()?.picture.as_ref());
        pictures.any(|media| *media.part == *name)
    };
    assert!(!has(&picture_part(1)) && !shown(&picture_part(1)), "the converted object's picture goes");
    assert!(has(&document_part(2)), "the other object's document keeps its part");
    assert!(shown(&picture_part(2)), "the other object's picture keeps its part");
}
