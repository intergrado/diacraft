//! What a save says of the objects, the tables and the pictures of an `.odg` that other programs see as a picture or an empty frame.

use diacraft_doc::{ForeignData, Media, Page, RawAttrs, RawElement, ShapeList};

use super::*;

const PNG: &[u8] = b"\x89PNG and more";
const SVM: &[u8] = b"VCLMTF and more";

/// A frame of an `.odg` that shows `picture` and keeps the element `element`, which names the entry `href`.
fn frame(id: u32, element: Option<(&str, &str)>, picture: Option<&[u8]>) -> Shape {
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Foreign;
    let slot = shape.ext.make_mut();
    slot.odf.style_name = Some(Arc::from("gr1"));
    if let Some((name, href)) = element {
        let attrs = RawAttrs::from_pairs([("xlink:href", href)]);
        slot.odf.kept.kept.push(0, RawNode::Element(RawElement { name: Arc::from(name), attrs, children: Vec::new() }));
    }
    let media = |bytes: &[u8]| Arc::new(Media { part: Arc::from("Pictures/p"), content_type: Arc::from(""), bytes: Arc::from(bytes) });
    shape.foreign = Some(Arc::new(ForeignData { picture: picture.map(media), ..ForeignData::default() }));
    shape
}

fn said(shapes: Vec<Shape>, natively: &[&str]) -> Vec<String> {
    let mut doc = Document::empty();
    let mut page = Page::new(1, "P");
    page.shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    doc.pages.push(Arc::new(page));
    let natively: Vec<Arc<str>> = natively.iter().map(|name| Arc::from(*name)).collect();
    words(&doc, &natively, "vsdm")
}

#[test]
fn each_kind_is_counted_by_what_stands_in_the_file() {
    let object = Some(("draw:object", "./Object 1"));
    let table = Some(("table:table", ""));
    let shapes = vec![
        frame(1, object, Some(PNG)),
        frame(2, object, Some(PNG)),
        frame(3, object, Some(SVM)),
        frame(4, object, None),
        frame(5, table, Some(PNG)),
        frame(6, table, None),
        frame(7, None, Some(SVM)),
        frame(8, None, Some(PNG)),
    ];
    assert_eq!(
        said(shapes, &[]),
        [
            "2 embedded objects are pictures in this file",
            "1 table is a picture in this file",
            "2 embedded objects with no picture that a .vsdm holds are empty frames",
            "1 table with no picture that a .vsdm holds is an empty frame",
            "1 picture in a format that a .vsdm does not hold is an empty frame",
        ]
    );
}

/// An object that the file holds as an embedding, a picture such a file holds, a shape of a VSDX drawing, and a picture that is linked and not held are none of them.
#[test]
fn what_goes_along_is_not_counted() {
    let mut led = frame(2, Some(("draw:object-ole", "./Object 2")), Some(PNG));
    Arc::make_mut(led.foreign.as_mut().unwrap()).rel_id = Some(Arc::from("rId1"));
    let mut of_a_vsdx = frame(3, None, Some(SVM));
    of_a_vsdx.ext = diacraft_doc::Ext::default();
    let spelled = |id: u32, href: &str| frame(id, Some(("draw:object-ole", href)), Some(PNG));
    let shapes = vec![spelled(1, "./Object 1"), led, of_a_vsdx, frame(4, None, Some(PNG)), frame(5, None, None), spelled(6, "./Object%201")];
    assert_eq!(said(shapes, &["Object 1"]), Vec::<String>::new());
}
