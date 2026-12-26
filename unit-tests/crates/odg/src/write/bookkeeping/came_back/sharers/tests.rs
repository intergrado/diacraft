//! Which objects of a drawing that is written whole are given entries of their own.

use super::*;
use diacraft_doc::package::NamedLeads;
use diacraft_doc::{ForeignData, Format, Media, Page, PartRole, RawElement, RawNode, ShapeType};

const TYPED: &str = "manifest:media-type";

/// The frame `id` of the object `Object {n}`, whose element holds an element with the id `mark`.
fn frame(id: u32, n: u32, mark: &str) -> Shape {
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Foreign;
    let inside = RawElement { name: Arc::from("text:p"), attrs: RawAttrs::from_pairs([("xml:id", mark)]), children: Vec::new() };
    let element = RawElement {
        name: Arc::from("draw:object"),
        attrs: RawAttrs::from_pairs([("xlink:href", format!("./Object {n}"))]),
        children: vec![RawNode::Element(inside)],
    };
    shape.ext.make_mut().odf.kept.kept.push(0, RawNode::Element(element));
    shape
}

/// A drawing with a page for each list of `pages` and the objects 1 and 2 in its package, each a folder with a row and one entry.
fn drawing(pages: Vec<Vec<Shape>>) -> Document {
    let mut doc = Document::empty();
    for (id, shapes) in (1..).zip(pages) {
        let mut page = Page::new(id, "P");
        page.shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
        doc.pages.push(Arc::new(page));
    }
    let entry = |n: u32| Part {
        format: Format::Odf,
        name: Arc::from(format!("Object {n}/content.xml")),
        media_type: Arc::from("text/xml"),
        role: PartRole::ObjectFile,
        manifest: RawAttrs::new(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(format!("the object {n}").as_bytes()),
    };
    doc.parts = SharedVec::from_vec([1, 2].map(|n| Arc::new(entry(n))).to_vec());
    let row = |n: u32| (Arc::from(format!("Object {n}/")), RawAttrs::from_pairs([(TYPED, "chart")]));
    doc.ext.make_mut().odf.manifest_rows = vec![row(1), row(2)];
    doc.named_leads = NamedLeads::of(&doc);
    doc
}

fn split(doc: &Document) -> Option<Document> {
    with_entries_of_their_own(doc, &mut WriteWork::default()).unwrap()
}

/// What each frame on the pages of `doc` names, and the id in it, in order.
fn frames(doc: &Document) -> Vec<(String, Option<String>)> {
    let shapes = doc.pages.iter().flat_map(|page| page.shapes.walk());
    let of = |shape: &Shape| {
        let data = shape.ext.get()?;
        let RawNode::Element(element) = &data.odf.kept.kept.iter().next()?.node else { return None };
        let RawNode::Element(inside) = element.children.first()? else { return None };
        Some((element.attrs.get("xlink:href")?.to_owned(), inside.attrs.get("xml:id").map(str::to_owned)))
    };
    shapes.filter_map(|(shape, _)| of(shape)).collect()
}

fn named(name: &str, id: Option<&str>) -> (String, Option<String>) {
    (name.to_owned(), id.map(str::to_owned))
}

#[test]
fn a_drawing_whose_objects_are_each_shown_once_is_as_it_is() {
    assert!(split(&drawing(vec![vec![frame(1, 1, "x")], vec![frame(1, 2, "y")]])).is_none());
    assert!(split(&Document::empty()).is_none());
}

/// On another page and in a group: the first frame keeps the entries, and each after it has the next number, with a row for its folder.
#[test]
fn each_frame_after_the_first_has_entries_of_its_own() {
    let mut group = Shape::new(9);
    group.children = ShapeList::from_vec(vec![Arc::new(frame(3, 1, "x"))]);
    let doc = drawing(vec![vec![frame(1, 1, "x"), frame(2, 2, "y")], vec![frame(1, 1, "x"), group]]);
    let out = split(&doc).unwrap();
    assert_eq!(frames(&out), [named("./Object 1", Some("x")), named("./Object 2", Some("y")), named("./Object 3", None), named("./Object 4", None)]);
    let parts: Vec<(&str, &[u8])> = out.parts.iter().map(|part| (&*part.name, &*part.bytes)).collect();
    let object = |n: u32| format!("the object {n}").into_bytes();
    assert_eq!(
        parts,
        [
            ("Object 1/content.xml", &object(1)[..]),
            ("Object 2/content.xml", &object(2)[..]),
            ("Object 3/content.xml", &object(1)[..]),
            ("Object 4/content.xml", &object(1)[..])
        ]
    );
    let first = doc.parts.iter().next().unwrap();
    assert!(out.parts.iter().skip(2).all(|part| Arc::ptr_eq(&part.bytes, &first.bytes)), "the bytes are held once");
    let rows: Vec<(&str, Option<&str>)> = out.ext.get().unwrap().odf.manifest_rows.iter().map(|(name, attrs)| (&**name, attrs.get(TYPED))).collect();
    assert_eq!(rows, ["Object 1/", "Object 2/", "Object 3/", "Object 4/"].map(|name| (name, Some("chart"))));
}

/// The picture that stands for a copy goes by the number of its object, in the folder it was in, and its bytes are held once. A number that a picture alone has is in use.
#[test]
fn the_picture_of_a_copy_goes_by_the_number_of_its_object() {
    let shows = |id: u32, n: u32, picture: &str| {
        let mut shape = frame(id, n, "x");
        let media = Media { part: Arc::from(picture), content_type: Arc::from("image/png"), bytes: Arc::from(&b"the picture"[..]) };
        shape.foreign = Some(Arc::new(ForeignData { picture: Some(Arc::new(media)), ..ForeignData::default() }));
        shape
    };
    for (was, new) in [("ObjectReplacements/Object 1", "ObjectReplacements/Object 8"), ("Pictures/chart.png", "Pictures/Object 8")] {
        let first = shows(1, 1, was);
        let copy = Shape { id: 3, ..first.clone() };
        let out = split(&drawing(vec![vec![first, shows(2, 2, "ObjectReplacements/Object 7"), copy]])).unwrap();
        let pictures: Vec<Arc<Media>> =
            out.pages.get(0).unwrap().shapes.iter().map(|shape| shape.foreign.as_ref().unwrap().picture.clone().unwrap()).collect();
        assert_eq!(pictures.iter().map(|picture| &*picture.part).collect::<Vec<_>>(), [was, "ObjectReplacements/Object 7", new]);
        assert!(Arc::ptr_eq(&pictures[0].bytes, &pictures[2].bytes));
        assert_eq!(frames(&out).last().unwrap().0, "./Object 8");
    }
}

/// Two objects of one id: the ids are the first one's, and the second keeps its entries.
#[test]
fn an_id_stands_once() {
    let out = split(&drawing(vec![vec![frame(1, 1, "x"), frame(2, 2, "x")]])).unwrap();
    assert_eq!(frames(&out), [named("./Object 1", Some("x")), named("./Object 2", None)]);
    assert_eq!(out.parts.len(), 2);
}

/// Frames that name an object the drawing lacks lead to nothing, however many there are.
#[test]
fn a_frame_that_leads_to_nothing_is_left_as_it_is() {
    assert!(split(&drawing(vec![vec![frame(1, 7, "x"), frame(2, 7, "y")]])).is_none());
}
