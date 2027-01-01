//! The names of entries that shapes say: where a shape may say one, which references are none, and which shape said which.

use super::walk::MAX_ELEMENT_DEPTH;
use super::*;
use crate::package::NamedLeads;
use crate::{ForeignData, Media, Page, Part, PartRole, RawAttrs, RawElement, RawNode, ShapeType, SharedVec, Text, TextPart};

fn element(name: &str, href: &str, children: Vec<RawNode>) -> RawNode {
    RawNode::Element(RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs([("xlink:href", href)]), children })
}

/// A shape that keeps an element of an OpenDocument file that says `href`.
fn keeping(id: u32, href: &str) -> Shape {
    let mut shape = Shape::new(id);
    shape.ext.make_mut().odf.kept.kept.push(0, element("draw:object", href, Vec::new()));
    shape
}

fn entry(name: &str) -> Arc<Part> {
    Arc::new(Part {
        format: Format::Odf,
        name: Arc::from(name),
        media_type: Arc::from(""),
        role: PartRole::Other,
        manifest: RawAttrs::new(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(&b"bytes"[..]),
    })
}

/// A drawing of the pages `pages`, each with its `ID`, and the entries `entries`.
fn drawing(pages: Vec<(u32, Vec<Shape>)>, entries: &[&str]) -> Document {
    let mut doc = Document::empty();
    for (id, shapes) in pages {
        let mut page = Page::new(id, "P");
        page.shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
        doc.pages.push(Arc::new(page));
    }
    doc.parts = SharedVec::from_vec(entries.iter().map(|name| entry(name)).collect());
    doc
}

fn place(sheet: u32, shape: u32) -> ShapePlace {
    ShapePlace { on_master: false, sheet, shape }
}

fn at(names: &EntryNames, place: ShapePlace) -> Vec<&str> {
    names.at(place).unwrap_or_default().iter().map(|name| &**name).collect()
}

#[test]
fn a_shape_says_the_names_in_its_markup_in_its_text_and_of_its_picture() {
    let mut shape = keeping(1, "./Object 1");
    let media = Media { part: Arc::from("ObjectReplacements/Object 1"), content_type: Arc::from("image/png"), bytes: Arc::from(&b"p"[..]) };
    let mut foreign = ForeignData { picture: Some(Arc::new(media)), ..ForeignData::default() };
    foreign.ext.make_mut().odf.kept.push(0, element("text:p", "in-the-image", Vec::new()));
    shape.foreign = Some(Arc::new(foreign));
    let frame = element("draw:frame", "", vec![element("draw:object", "./Object 2", Vec::new())]);
    let mut text = Text { parts: vec![TextPart::Chars(Arc::from("see ")), TextPart::OdfRaw(Box::new(frame))], ..Text::default() };
    text.ext.make_mut().odf.kept.kept.push(0, element("draw:frame", "Object 3", Vec::new()));
    shape.text = Some(Arc::new(text));
    let mut said = entry_names_of(&shape).unwrap();
    said.sort_unstable();
    assert_eq!(said, ["./Object 1", "./Object 2", "Object 3", "ObjectReplacements/Object 1", "in-the-image"]);
}

#[test]
fn a_reference_to_no_entry_of_the_package_is_no_name() {
    for href in ["", "#page2", "http://example.org/a", "mailto:a@example.org", "../beside.ods", "..", "/root", "file:///a/b"] {
        assert_eq!(entry_names_of(&keeping(1, href)), Some(Vec::new()), "{href}");
    }
    for href in ["Object 1", "./Object 1/", "Pictures/a:b.png", "a%20b"] {
        assert_eq!(entry_names_of(&keeping(1, href)), Some(vec![href]));
    }
}

#[test]
fn the_note_says_which_shape_of_which_page_said_a_name() {
    let mut group = keeping(4, "Object 4");
    group.children = ShapeList::from_vec(vec![Arc::new(keeping(5, "Object 5"))]);
    let doc = drawing(vec![(1, vec![keeping(1, "Object 1"), Shape::new(2), group]), (2, vec![keeping(1, "Object 1")])], &["Object 1/content.xml"]);
    let note = NamedLeads::of(&doc);
    let names = note.entries().expect("a note");
    assert_eq!((at(names, place(1, 1)), at(names, place(2, 1))), (vec!["Object 1"], vec!["Object 1"]));
    assert_eq!((at(names, place(1, 4)), at(names, place(1, 5))), (vec!["Object 4"], vec!["Object 5"]), "a group says its own alone");
    assert!(names.at(place(1, 2)).is_none() && names.at(place(3, 1)).is_none());
    assert_eq!(names.all().count(), 4);
    let text: usize = names.all().map(str::len).sum();
    assert_eq!(NamedLeads::most_bytes(&doc), (4 * NAME_BYTES + text) as u64);
}

/// A shape that says one name over and over, among others, has each once.
#[test]
fn a_name_that_a_shape_says_again_is_noted_once() {
    let mut shape = keeping(1, "Object 2");
    for href in ["Object 1", "Object 2", "Object 1"] {
        shape.ext.make_mut().odf.kept.kept.push(0, element("draw:object", href, Vec::new()));
    }
    let names = EntryNames::of(&drawing(vec![(1, vec![shape])], &["Object 1/content.xml"])).unwrap();
    assert_eq!(at(&names, place(1, 1)), ["Object 1", "Object 2"]);
}

/// The frame of an object that names no entry, as a table with no preview and an object of a flat drawing do.
#[test]
fn the_place_of_an_object_is_noted_with_no_name_in_a_drawing_of_an_opendocument_file() {
    let table = |kind| {
        let mut shape = Shape::new(3);
        shape.kind = kind;
        let element = RawElement { name: Arc::from("table:table"), attrs: RawAttrs::new(), children: Vec::new() };
        shape.ext.make_mut().odf.kept.kept.push(0, RawNode::Element(element));
        shape
    };
    let mut doc = drawing(vec![(1, vec![table(ShapeType::Foreign), Shape::new(4)])], &[]);
    assert!(NamedLeads::of(&doc).is_empty(), "the drawing is of no OpenDocument file");
    doc.ext.make_mut().odf.mimetype = Some(Arc::from("application/vnd.oasis.opendocument.graphics"));
    let note = NamedLeads::of(&doc);
    let names = note.entries().expect("a note");
    assert_eq!((names.at(place(1, 3)), names.at(place(1, 4))), (Some(&[][..]), None));
    assert_eq!((names.all().count(), NamedLeads::most_bytes(&doc)), (0, NAME_BYTES as u64));
    let mut plain = drawing(vec![(1, vec![table(ShapeType::Shape)])], &[]);
    plain.ext = doc.ext.clone();
    assert!(NamedLeads::of(&plain).is_empty(), "words of a shape that hold a table are no object");
}

#[test]
fn a_drawing_with_no_entry_that_a_shape_could_own_has_no_note_and_costs_nothing() {
    for entries in [&[][..], &["Thumbnails/thumbnail.png", "Configurations2/menubar/", "META-INF/x"][..]] {
        let doc = drawing(vec![(1, vec![keeping(1, "Object 1")])], entries);
        assert!(NamedLeads::of(&doc).is_empty());
        assert_eq!(NamedLeads::most_bytes(&doc), 0);
    }
}

/// The note of a drawing whose shapes a reader let go of one by one takes what it does while they are there: their names where an entry may be theirs, and their objects in an OpenDocument drawing.
#[test]
fn the_shapes_let_go_of_take_what_they_do_in_the_drawing() {
    let mut object = keeping(3, "Object 3");
    object.kind = ShapeType::Foreign;
    let mut group = keeping(4, "Object 4");
    group.children = ShapeList::from_vec(vec![Arc::new(keeping(5, "Object 5")), Arc::new(object)]);
    let shapes = [keeping(1, "Object 1"), Shape::new(2), group];
    for (entries, of_odf, names) in [(&["Object 1/content.xml"][..], true, 4), (&["Object 1/content.xml"], false, 4), (&[], true, 0), (&[], false, 0)]
    {
        let with = |shapes: Vec<Shape>| {
            let mut doc = drawing(vec![(1, shapes)], entries);
            if of_odf {
                doc.ext.make_mut().odf.mimetype = Some(Arc::from("application/vnd.oasis.opendocument.graphics"));
            }
            doc
        };
        let whole = NamedLeads::most_bytes(&with(shapes.to_vec()));
        assert_eq!(whole, (names * (NAME_BYTES + "Object 1".len()) + usize::from(of_odf) * NAME_BYTES) as u64);
        let let_go = shapes.iter().map(EntryBytes::of).fold(EntryBytes::default(), EntryBytes::and);
        assert_eq!(NamedLeads::most_bytes_with(&with(Vec::new()), let_go), whole);
        let first_stays = let_go.without(EntryBytes::of(&shapes[0]));
        assert_eq!(NamedLeads::most_bytes_with(&with(vec![shapes[0].clone()]), first_stays), whole);
    }
}

#[test]
fn the_parts_that_make_the_package_are_told_by_their_names() {
    for name in ["mimetype", "content.xml", "META-INF/manifest.xml", "Thumbnails", "Basic/Standard/a.xml", ""] {
        assert!(makes_the_package(name), "{name}");
    }
    for name in ["Object 1/content.xml", "Pictures/a.png", "Basics/a", "Thumbnails2"] {
        assert!(!makes_the_package(name), "{name}");
    }
}

#[test]
fn a_shape_past_the_depth_of_elements_has_no_names() {
    let mut node = element("a", "Object 1", Vec::new());
    for _ in 0..MAX_ELEMENT_DEPTH {
        node = element("a", "", vec![node]);
    }
    let mut shape = Shape::new(1);
    shape.passthrough.push(0, node);
    assert_eq!(entry_names_of(&shape), None);
}
