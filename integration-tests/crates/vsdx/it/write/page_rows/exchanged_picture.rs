//! A save into a file of a shape whose picture is another one than the file's: the new picture is written, the old part leaves the package when nothing shows it any more, and what cannot be written
//! is refused in words that name the picture.

use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Media, RawAttrs, Shape, ShapeList};
use diacraft_testkit::package::{DIR, MasterSpec, OD, PageSpec, Pkg, VsdxBuilder, cell};
use diacraft_vsdx::{OriginalBytes, WriteOptions, write_with};

use crate::read_ok;
use crate::support::saved::{Saved, shape_in, with_shapes};
use crate::write::model::model_writer::{CT_OLE, PAGE1, package, text_of};

const OLD: &[u8] = b"\x89PNG the old picture";
const NEW: &[u8] = b"\x89PNG the new picture";

const PICTURE_WORDS: &str = "a picture was changed that cannot be written into this file. Use Save As to save the drawing as a .diacraft file";

/// A shape of `id` that shows the picture of row `rel` of its part.
fn picture_shape(id: u32, rel: &str) -> String {
    let data = format!(r#"<ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="{rel}"/></ForeignData>"#);
    format!(r#"<Shape ID="{id}" Type="Foreign" Odd="kept">{}{data}<Extra>a note</Extra></Shape>"#, cell("PinX", "1"))
}

fn media(part: &str, bytes: &[u8]) -> Arc<Media> {
    Arc::new(Media { part: Arc::from(part), content_type: Arc::from("image/png"), bytes: Arc::from(bytes) })
}

/// The data a command gives a shape for a picture of `bytes`: no relationship yet.
fn new_data(bytes: &[u8]) -> Arc<ForeignData> {
    Arc::new(ForeignData {
        attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")]),
        picture: Some(media("media/image9.png", bytes)),
        ..ForeignData::default()
    })
}

/// The first shape of `id` of `list` given `data`.
fn give(list: &mut ShapeList, id: u32, data: Arc<ForeignData>) {
    let at = list.iter().position(|shape| shape.id == id).expect("the shape");
    let shape: &mut Shape = Arc::make_mut(list.get_mut(at).expect("the shape"));
    shape.foreign = Some(data);
}

fn a_page_with(shapes: &str) -> VsdxBuilder {
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(shapes).rel("rId1", &format!("{OD}image"), "../media/image1.png")).with(Pkg::new().part(
        "/visio/media/image1.png",
        "image/png",
        OLD,
    ))
}

/// The pictures of the file.
fn pictures(bytes: &[u8]) -> Vec<Vec<u8>> {
    let file = package(bytes);
    let mut out: Vec<Vec<u8>> = file.parts().filter(|part| part.contains("/media/")).map(|part| file.part(part).unwrap().to_vec()).collect();
    out.sort();
    out
}

/// What the shape `id` of `list` shows.
fn shown(list: &ShapeList, id: u32) -> Option<Vec<u8>> {
    list.walk().find(|(shape, _)| shape.id == id).and_then(|(shape, _)| shape.foreign.as_ref()?.picture.as_ref().map(|m| m.bytes.to_vec()))
}

/// The save of `doc` into the file `saved`, and the Save after it with no edit, which leaves the bytes.
#[track_caller]
fn saved_twice(saved: &Saved, doc: &Document) -> Saved {
    let next = saved.save(doc);
    assert_eq!(next.save(&next.document).bytes, next.bytes, "the Save with no edit leaves the file's bytes");
    next
}

#[test]
fn a_picture_exchanged_in_a_shape_is_written_and_what_the_shape_keeps_stays() {
    let file = Saved::opened(a_page_with(&picture_shape(7, "rId1")).build());
    let edited = with_shapes(&file.document, 0, |shapes| give(shapes, 7, new_data(NEW)));
    let next = saved_twice(&file, &edited);
    assert_eq!(pictures(&next.bytes), [NEW.to_vec()], "the old picture is not in the file");
    let shape = shape_in(&next.bytes, 7);
    assert_eq!(shape.foreign.as_ref().and_then(|f| f.picture.as_ref()).map(|m| m.bytes.to_vec()), Some(NEW.to_vec()));
    let page = text_of(&next.bytes, PAGE1);
    assert!(page.contains(r#"Odd="kept""#) && page.contains("<Extra>a note</Extra>"), "{page}");
    assert_eq!(next.rows().len(), 1, "one row, to the new picture: {:?}", next.rows());
}

#[test]
fn a_picture_exchanged_on_a_background_page_is_written() {
    let original = VsdxBuilder::new()
        .page(PageSpec::new(1, "Behind").attrs(r#" Background="1""#).shapes(&picture_shape(7, "rId1")).rel(
            "rId1",
            &format!("{OD}image"),
            "../media/image1.png",
        ))
        .page(PageSpec::new(2, "P").attrs(r#" BackPage="1""#))
        .with(Pkg::new().part("/visio/media/image1.png", "image/png", OLD))
        .build();
    let file = Saved::opened(original);
    let edited = with_shapes(&file.document, 0, |shapes| give(shapes, 7, new_data(NEW)));
    let next = saved_twice(&file, &edited);
    assert_eq!(pictures(&next.bytes), [NEW.to_vec()]);
    assert_eq!(shown(&next.document.pages.get(0).unwrap().shapes, 7), Some(NEW.to_vec()));
}

/// A master of one picture shape, `ID` 5, and a page that has no instance of it.
fn a_master_with_a_picture() -> Vec<u8> {
    let master = MasterSpec::new(1, "M").shapes(&picture_shape(5, "rId1")).rel("rId1", &format!("{OD}image"), "../media/image1.png");
    VsdxBuilder::new().page(PageSpec::new(1, "P")).master(master).with(Pkg::new().part("/visio/media/image1.png", "image/png", OLD)).build()
}

fn with_master(doc: &Document, change: impl FnOnce(&mut ShapeList)) -> Document {
    let mut out = doc.clone();
    Arc::make_mut(out.masters.get_mut(0).expect("a master")).edit_shapes(change);
    out
}

#[test]
fn a_picture_exchanged_in_a_masters_shape_is_written() {
    let file = Saved::opened(a_master_with_a_picture());
    let edited = with_master(&file.document, |shapes| give(shapes, 5, new_data(NEW)));
    let next = saved_twice(&file, &edited);
    assert_eq!(pictures(&next.bytes), [NEW.to_vec()]);
    assert_eq!(shown(&next.document.masters.get(0).unwrap().shapes, 5), Some(NEW.to_vec()));
}

#[test]
fn a_picture_shape_new_to_a_master_the_file_has_is_written() {
    // As a master window leaves it: the picture shape taken out and another one put in.
    let file = Saved::opened(a_master_with_a_picture());
    let edited = with_master(&file.document, |shapes| {
        let mut new = Shape::new(6);
        new.kind = diacraft_doc::ShapeType::Foreign;
        new.foreign = Some(new_data(NEW));
        *shapes = ShapeList::from_vec(vec![Arc::new(new)]);
    });
    let next = saved_twice(&file, &edited);
    assert_eq!(pictures(&next.bytes), [NEW.to_vec()]);
    assert_eq!(shown(&next.document.masters.get(0).unwrap().shapes, 6), Some(NEW.to_vec()));
}

#[test]
fn a_part_two_shapes_show_stays_for_the_other_when_one_gets_another_picture() {
    let shapes = format!("{}{}", picture_shape(7, "rId1"), picture_shape(8, "rId1"));
    let file = Saved::opened(a_page_with(&shapes).build());
    let edited = with_shapes(&file.document, 0, |shapes| give(shapes, 8, new_data(NEW)));
    let next = saved_twice(&file, &edited);
    assert_eq!(pictures(&next.bytes), [NEW.to_vec(), OLD.to_vec()]);
    let page = &next.document.pages.get(0).unwrap().shapes;
    assert_eq!((shown(page, 7), shown(page, 8)), (Some(OLD.to_vec()), Some(NEW.to_vec())));
}

#[test]
fn a_foreign_shape_that_had_no_data_of_a_picture_is_given_one() {
    let file = Saved::opened(VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(r#"<Shape ID="7" Type="Foreign" Odd="kept"/>"#)).build());
    let edited = with_shapes(&file.document, 0, |shapes| give(shapes, 7, new_data(NEW)));
    let next = saved_twice(&file, &edited);
    assert_eq!(pictures(&next.bytes), [NEW.to_vec()]);
    assert!(text_of(&next.bytes, PAGE1).contains(r#"Odd="kept""#));
}

/// What a person is told when the save of `doc` into `original` is refused.
#[track_caller]
fn refused(original: &[u8], baseline: &Document, doc: &Document) -> String {
    let original = OriginalBytes { bytes: original, baseline: Some(baseline) };
    match write_with(doc, Some(&original), &WriteOptions::default()) {
        Ok(_) => panic!("the save was made"),
        Err(refusal) => refusal.for_a_person(),
    }
}

#[test]
fn a_picture_the_file_names_by_a_link_is_not_exchanged_and_the_words_name_it() {
    let original = VsdxBuilder::new()
        .page(PageSpec::new(1, "P").shapes(&picture_shape(7, "rId1")))
        .with(Pkg::new().rel_external(PAGE1, "rId1", &format!("{OD}image"), "http://example.test/a.png"))
        .build();
    let (doc, _) = read_ok(&original);
    let edited = with_shapes(&doc, 0, |shapes| give(shapes, 7, new_data(NEW)));
    assert_eq!(refused(&original, &doc, &edited), PICTURE_WORDS);
}

/// A page with an embedded object (`ID` 1) that holds a picture of its own.
fn a_page_with_an_object() -> Vec<u8> {
    let part = format!("{DIR}/embeddings/oleObject1.bin");
    let parts = Pkg::new().part(&format!("{DIR}/media/icon.png"), "image/png", OLD).part(&part, CT_OLE, b"an object").rel(
        &part,
        "rId1",
        &format!("{OD}image"),
        "../media/icon.png",
    );
    let data = r#"<ForeignData ForeignType="Object" ObjectType="2"><Rel r:id="rId1"/></ForeignData>"#;
    let shape = format!(r#"<Shape ID="1" Type="Foreign">{}{data}</Shape>"#, cell("PinX", "1"));
    let page = PageSpec::new(1, "P1").shapes(&shape).rel("rId1", &format!("{OD}oleObject"), "../embeddings/oleObject1.bin");
    VsdxBuilder::new().page(page).with(parts).build()
}

#[test]
fn another_picture_for_an_embedded_object_is_not_written_and_the_words_name_it() {
    let original = a_page_with_an_object();
    let (doc, _) = read_ok(&original);
    // The object kept with another picture of it, and a picture put in the object's place.
    let other_fallback = with_shapes(&doc, 0, |shapes| {
        let held = shapes.get(0).unwrap().foreign.clone().expect("the object");
        let mut data = ForeignData::clone(&held);
        data.picture = Some(media("media/image9.png", NEW));
        give(shapes, 1, Arc::new(data));
    });
    let a_picture = with_shapes(&doc, 0, |shapes| give(shapes, 1, new_data(NEW)));
    for edited in [other_fallback, a_picture] {
        assert_eq!(refused(&original, &doc, &edited), PICTURE_WORDS);
    }
}
