//! Which objects of a drawing are told to have come back whole: by their places, by the names they say, and by the entries that the drawing holds.

use super::*;
use diacraft_doc::package::NamedLeads;
use diacraft_doc::{ForeignData, Format, Media, Page, Part, PartRole, RawAttrs, RawElement, RawNode, ShapeList, ShapeType, SharedVec};

const NONE: [(u32, u32); 0] = [];

const ENTRIES: [&str; 3] = ["Object 1/content.xml", "Object 1/styles.xml", "Object 2/content.xml"];

/// A frame round an object that says `hrefs`, and that shows the picture of the entry `picture`.
fn frame(id: u32, hrefs: &[&str], picture: Option<&str>) -> Shape {
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Foreign;
    for href in hrefs {
        let element = RawElement { name: Arc::from("draw:object"), attrs: RawAttrs::from_pairs([("xlink:href", *href)]), children: Vec::new() };
        shape.ext.make_mut().odf.kept.kept.push(0, RawNode::Element(element));
    }
    shape.foreign = picture.map(|name| {
        let media = Media { part: Arc::from(name), content_type: Arc::from("image/png"), bytes: Arc::from(&b"p"[..]) };
        Arc::new(ForeignData { picture: Some(Arc::new(media)), ..ForeignData::default() })
    });
    shape
}

/// A drawing of an `.odg` with `shapes` on the page of the `ID` 1 and the entries `entries`, as it was read.
fn drawing(shapes: Vec<Shape>, entries: &[&str]) -> Document {
    let mut doc = Document::empty();
    doc.ext.make_mut().odf.mimetype = Some(Arc::from("application/vnd.oasis.opendocument.graphics"));
    doc.pages.push(Arc::new(page(1, shapes)));
    let entry = |name: &&str| Part {
        format: Format::Odf,
        name: Arc::from(*name),
        media_type: Arc::from("text/xml"),
        role: PartRole::Other,
        manifest: RawAttrs::new(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(&b"bytes"[..]),
    };
    doc.parts = SharedVec::from_vec(entries.iter().map(|name| Arc::new(entry(name))).collect());
    doc.named_leads = NamedLeads::of(&doc);
    doc
}

fn page(id: u32, shapes: Vec<Shape>) -> Page {
    let mut page = Page::new(id, "P");
    page.shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    page
}

/// The objects of `doc` that came back, in order.
fn back(doc: &Document) -> Vec<(u32, u32)> {
    let mut found: Vec<(u32, u32)> = objects_that_came_back(doc).into_iter().collect();
    found.sort_unstable();
    found
}

#[test]
fn an_object_that_says_at_its_place_what_it_said_came_back() {
    let read = drawing(vec![frame(3, &["./Object 1"], Some("ObjectReplacements/Object 1")), frame(4, &["Object%202/"], None)], &ENTRIES);
    assert_eq!(back(&read), [(1, 3), (1, 4)]);
    let mut group = Shape::new(9);
    group.children = ShapeList::from_vec(vec![Arc::new(frame(3, &["./Object 1"], None))]);
    assert_eq!(back(&drawing(vec![group], &ENTRIES)), [(1, 3)], "a member of a group is a shape of its page");
}

/// A copy stands at a place of its own, or says other names than the object of its place did.
#[test]
fn a_copy_of_an_object_did_not_come_back() {
    let object = || frame(3, &["./Object 1"], None);
    let read = drawing(vec![object(), Shape::new(4)], &ENTRIES);
    let with = |pages: Vec<Page>| {
        let mut doc = read.clone();
        doc.pages = SharedVec::from_vec(pages.into_iter().map(Arc::new).collect());
        doc
    };
    assert_eq!(back(&with(vec![page(1, vec![object(), frame(5, &["./Object 1"], None)])])), [(1, 3)], "another shape");
    assert_eq!(back(&with(vec![page(1, vec![frame(4, &["./Object 1"], None)])])), NONE, "the place of a shape that was no object");
    assert_eq!(back(&with(vec![page(2, vec![object()])])), NONE, "another page");
    assert_eq!(back(&with(vec![page(1, vec![frame(3, &["./Object 2"], None)])])), NONE, "another object");
    assert_eq!(back(&with(vec![page(1, vec![frame(3, &["./Object 1", "./Object 2"], None)])])), NONE, "more than it said");
    assert_eq!(back(&with(vec![page(1, vec![frame(3, &["./Object 1", "./Object 1"], None)])])), [(1, 3)], "a name said twice is one");
}

/// Nothing is written half: an entry that the drawing lacks, or an image of the frame that it holds no picture of, and the object is told by no one.
#[test]
fn an_object_that_lacks_something_did_not_come_back() {
    for hrefs in [&["./Object 7"][..], &["./Object 1", "Pictures/gone.png"], &["./Object 1", "./ObjectReplacements/Object 1"]] {
        assert_eq!(back(&drawing(vec![frame(3, hrefs, None)], &ENTRIES)), NONE, "{hrefs:?}");
    }
    let shows = frame(3, &["./Object 1", "./ObjectReplacements/Object 1"], Some("ObjectReplacements/Object 1"));
    assert_eq!(back(&drawing(vec![shows], &ENTRIES)), [(1, 3)], "the shape holds the picture it shows");
    let mut lost = frame(3, &["./Object 1"], None);
    lost.foreign = Some(Arc::default());
    assert_eq!(back(&drawing(vec![lost], &ENTRIES)), NONE, "an image whose picture is not there");
    // The entries were there when the drawing was read, and a command took them out since.
    let mut doc = drawing(vec![frame(3, &["./Object 1"], None)], &ENTRIES);
    doc.parts = SharedVec::default();
    assert_eq!(back(&doc), NONE);
}

/// The file named a picture for the object and had none, as other programs write one: the object is whole without it. The same name beside an object that lacks its own files is no help.
#[test]
fn an_object_whose_picture_the_file_named_and_lacked_came_back() {
    let names = |object: &str| {
        let mut shape = frame(3, &[object], None);
        let mut foreign = ForeignData::default();
        foreign.ext.make_mut().odf.raw = RawAttrs::from_pairs([("xlink:href", "./ObjectReplacements/Object 1"), ("xlink:type", "simple")]);
        shape.foreign = Some(Arc::new(foreign));
        drawing(vec![shape], &ENTRIES)
    };
    assert_eq!(back(&names("./Object 1")), [(1, 3)]);
    assert_eq!(back(&names("./Object 7")), NONE);
}

/// A table with no preview, and any object of a flat drawing: all of it is in its frame.
#[test]
fn an_object_that_names_no_entry_came_back_at_its_place_alone() {
    let read = drawing(vec![frame(3, &[], None), frame(4, &[""], None)], &[]);
    assert_eq!(back(&read), [(1, 4)], "a shape with no element of an object is none");
    let mut doc = read.clone();
    doc.pages = SharedVec::from_vec(vec![Arc::new(page(1, vec![frame(5, &[""], None)]))]);
    assert_eq!(back(&doc), NONE);
    for entries in [&[][..], &ENTRIES] {
        assert_eq!(back(&drawing(vec![frame(3, &[""], Some(INLINE_PART))], entries)), [(1, 3)], "the picture that stands for it is in the frame too");
    }
}

/// A flat drawing holds the picture of an object in its frame too, and a package may: no entry is named by it.
#[test]
fn an_object_whose_picture_stands_in_its_markup_came_back() {
    for entries in [&[][..], &ENTRIES[..]] {
        let read = drawing(vec![frame(3, &[""], Some(INLINE_PART))], entries);
        assert_eq!(back(&read), [(1, 3)], "{} entries", entries.len());
    }
    let read = drawing(vec![frame(3, &["./Object 1"], Some(INLINE_PART))], &ENTRIES);
    assert_eq!(back(&read), [(1, 3)], "an entry beside it");
    let mut doc = read.clone();
    doc.pages = SharedVec::from_vec(vec![Arc::new(page(1, vec![frame(3, &["./Object 2"], Some(INLINE_PART))]))]);
    assert_eq!(back(&doc), NONE, "another object");
}

/// The frame of a text box that holds an object is no object itself: its words are not kept as markup of the frame.
#[test]
fn a_shape_that_is_no_picture_frame_did_not_come_back() {
    let mut shape = frame(3, &["./Object 1"], None);
    shape.kind = ShapeType::Shape;
    assert_eq!(back(&drawing(vec![shape], &ENTRIES)), NONE);
    assert_eq!(back(&Document::empty()), NONE);
}
