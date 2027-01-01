use diacraft_doc::{ForeignData, Page, Part, PartRole, RawAttrs, RawElement, RawNode, Shape, ShapeType};

use super::*;

fn part(format: Format, name: &str, bytes: &[u8]) -> Arc<Part> {
    Arc::new(Part {
        format,
        name: Arc::from(name),
        media_type: Arc::from("application/octet-stream"),
        role: PartRole::Other,
        manifest: RawAttrs::new(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(bytes),
    })
}

fn holding(parts: Vec<Arc<Part>>) -> Document {
    let mut doc = Document::empty();
    doc.parts = SharedVec::from_vec(parts);
    doc
}

fn names_of(doc: &Document) -> Vec<String> {
    doc.parts.iter().map(|p| p.name.to_string()).collect()
}

fn named(names: &[&str]) -> Vec<Arc<str>> {
    names.iter().map(|n| Arc::from(*n)).collect()
}

#[test]
fn the_parts_of_the_other_format_that_went_natively_are_taken_out_and_nothing_else() {
    let doc = holding(vec![
        part(Format::Odf, "Object 1", b"a"),
        part(Format::Odf, "Basic/Standard/Module1.xml", b"m"),
        part(Format::Vsdx, "Object 1", b"v"),
        part(Format::Odf, "Object 2", b"b"),
    ]);
    let out = without_parts(Cow::Borrowed(&doc), &named(&["Object 1", "Object 3"]));
    assert_eq!(
        names_of(&out),
        ["Basic/Standard/Module1.xml", "Object 1", "Object 2"],
        "the ODF part of the name goes, and the VSDX part of the same name is the file's own"
    );
    assert!(out.parts.iter().any(|p| p.format == Format::Vsdx && &*p.name == "Object 1"));
    assert_eq!(names_of(&doc).len(), 4, "the drawing the caller holds keeps them");
}

#[test]
fn a_drawing_that_holds_none_of_them_is_not_copied() {
    let doc = holding(vec![part(Format::Odf, "Object 2", b"b"), part(Format::Vsdx, "Object 1", b"v")]);
    assert!(matches!(without_parts(Cow::Borrowed(&doc), &named(&["Object 1"])), Cow::Borrowed(_)), "the only part of that name is the file's own");
    assert!(matches!(without_parts(Cow::Borrowed(&doc), &[]), Cow::Borrowed(_)), "no names, no walk");
    let empty = Document::empty();
    assert!(matches!(without_parts(Cow::Borrowed(&empty), &named(&["Object 1"])), Cow::Borrowed(_)));
}

#[test]
fn a_copy_that_is_given_is_taken_out_of_in_place_and_not_copied_again() {
    let doc = holding(vec![part(Format::Odf, "Object 1", b"a")]);
    let out = without_parts(Cow::Owned(doc), &named(&["Object 1"]));
    assert!(out.parts.is_empty());
    assert!(matches!(out, Cow::Owned(_)));
}

#[test]
fn the_names_of_two_saves_are_joined_without_repeating_one() {
    let joined = union(&named(&["Object 1", "Object 2"]), &named(&["Object 2", "Object 3"]));
    assert_eq!(joined.iter().map(|n| &**n).collect::<Vec<_>>(), ["Object 1", "Object 2", "Object 3"]);
    assert!(union(&[], &[]).is_empty());
}

/// The frame of the object `href`, which names the row `row`.
fn frame(id: u32, href: &str, row: Option<&str>) -> Arc<Shape> {
    let mut shape = Shape { kind: ShapeType::Foreign, ..Shape::new(id) };
    shape.foreign = Some(Arc::new(ForeignData { rel_id: row.map(Arc::from), ..ForeignData::default() }));
    let element = RawElement { name: Arc::from("draw:object-ole"), attrs: RawAttrs::from_pairs([("xlink:href", href)]), children: Vec::new() };
    shape.ext.make_mut().odf.kept.kept.push(0, RawNode::Element(element));
    Arc::new(shape)
}

/// A frame that an undo brought back names no row of the file: whether the file holds its object still is the writer's to say, which needs the object for that.
#[test]
fn the_object_of_a_frame_that_names_no_row_stays() {
    let mut doc = holding(vec![part(Format::Odf, "Object 1", b"a"), part(Format::Odf, "Object 2", b"b"), part(Format::Odf, "Object 3", b"c")]);
    let mut group = Shape { kind: ShapeType::Group, ..Shape::new(3) };
    group.children.push(frame(4, "Object%203", None));
    let mut page = Page::new(1, "P");
    for shape in [frame(1, "./Object 1", None), frame(2, "./Object 2", Some("rId1")), Arc::new(group)] {
        page.shapes.push(shape);
    }
    doc.pages.push(Arc::new(page));
    assert_eq!(names_of(&without_parts(Cow::Borrowed(&doc), &named(&["Object 1", "Object 2", "Object 3"]))), ["Object 1", "Object 3"]);
    assert!(matches!(without_parts(Cow::Borrowed(&doc), &named(&["Object 1", "Object 3"])), Cow::Borrowed(_)), "nothing goes, and nothing is copied");
}
