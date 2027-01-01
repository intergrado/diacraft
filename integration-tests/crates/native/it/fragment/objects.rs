//! The objects of the shapes format: the documents of embedded objects and the addresses of linked ones come with the shapes. The bytes are another program's, so each rule of what may come is broken
//! here by a package that the writer of a fragment would never write.

use diacraft_doc::{Format, Rel, VsdxHeld};
use diacraft_native::fragment::{MAX_ADDRESS_BYTES, OBJECTS_SOURCE};
use diacraft_native::{Kind, State, WriteOptions};

use super::*;

const OD: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const FIRST: &str = "/visio/embeddings/document1.docx";
const SECOND: &str = "/visio/embeddings/oleObject1.bin";
const PLAN: &str = "file:///C:/plans/plan.docx";

fn document(name: &str, bytes: &[u8]) -> Arc<Part> {
    Arc::new(Part {
        format: Format::Vsdx,
        name: Arc::from(name),
        media_type: Arc::from("application/vnd.openxmlformats-officedocument.oleObject"),
        role: PartRole::Embedding,
        manifest: RawAttrs::new(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(bytes),
    })
}

fn row(id: &str, kind: &str, target: &str, external: bool) -> Rel {
    Rel { source: Arc::from(OBJECTS_SOURCE), id: Arc::from(id), kind: Arc::from(format!("{OD}/{kind}")), target: Arc::from(target), external }
}

/// A shape that shows `media` for the object that the relationship `id` leads to.
fn object(id: u32, rel: &str, media: &Arc<Media>) -> Arc<Shape> {
    let mut made = pictured(id, media);
    let attrs = RawAttrs::from_pairs([("ForeignType", "Object"), ("ObjectType", "1")]);
    made.foreign = Some(Arc::new(ForeignData { attrs, picture: Some(Arc::clone(media)), rel_id: Some(Arc::from(rel)), ..ForeignData::default() }));
    made.set_rel_source(Some(OBJECTS_SOURCE));
    Arc::new(made)
}

/// Two shapes that show one document, a third that shows another in a group, and one of a linked object.
fn with_objects() -> Fragment {
    let shown = media("media/image1.png", &picture(3));
    let mut group = shape(3);
    group.kind = ShapeType::Group;
    group.children = ShapeList::from_vec(vec![object(4, "rId2", &shown)]);
    let mut doc = Document::empty();
    let mut page = Page::new(1, "Clipboard");
    page.shapes = ShapeList::from_vec(vec![object(1, "rId1", &shown), object(2, "rId1", &shown), Arc::new(group), object(5, "rId3", &shown)]);
    doc.pages.push(Arc::new(page));
    doc.parts.push(document(FIRST, b"the first document"));
    doc.parts.push(document(SECOND, b"the second document"));
    set_rows(&mut doc, vec![row("rId1", "package", FIRST, false), row("rId2", "oleObject", SECOND, false), row("rId3", "oleObject", PLAN, true)]);
    Fragment { document: doc, bounds: [0.0, 0.0, 1.0, 1.0], entries: vec![Entry::default(); 4], masters: Vec::new(), source: None }
}

fn set_rows(doc: &mut Document, rels: Vec<Rel>) {
    doc.vsdx = Some(Arc::new(VsdxHeld { rels, ..VsdxHeld::default() }));
}

/// The fragment whose package holds `doc`, whatever it is: the writer of a fragment is not asked.
fn hostile(doc: &Document) -> Vec<u8> {
    let (meta, _) = split(&fragment::encode(&with_objects()).unwrap());
    let options = WriteOptions { kind: Kind::Drawing, written_by: "another program".to_owned(), preview: None, limits: limits() };
    build(VERSION, &meta, &diacraft_native::write(doc, &State::default(), None, &options).unwrap().bytes)
}

#[test]
fn a_copy_with_objects_reads_back_whole() {
    let want = with_objects();
    let bytes = fragment::encode(&want).unwrap();
    assert_eq!(bytes, fragment::encode(&want).unwrap(), "the same fragment is the same bytes");
    let back = decode(&bytes).unwrap();
    assert_eq!(back.document.pages, want.document.pages);
    assert_eq!(back.document.vsdx.as_ref().unwrap().rels, want.document.vsdx.as_ref().unwrap().rels);
    let parts = |f: &Fragment| {
        f.document.parts.iter().map(|part| (part.name.to_string(), part.media_type.to_string(), part.bytes.to_vec())).collect::<Vec<_>>()
    };
    assert_eq!(parts(&back), parts(&want));
    // What the hostile fragments below are made with changes nothing by itself.
    assert!(decode(&hostile(&want.document)).is_ok());
}

/// Changes the document `at` of `doc`.
fn change_part(doc: &mut Document, at: usize, change: &dyn Fn(&mut Part)) {
    let mut parts: Vec<Arc<Part>> = doc.parts.iter().cloned().collect();
    change(Arc::make_mut(&mut parts[at]));
    doc.parts = parts.into_iter().collect();
}

/// Changes the relationship `at` of `doc`.
fn change_row(doc: &mut Document, at: usize, change: &dyn Fn(&mut Rel)) {
    let mut rels = doc.vsdx.as_ref().unwrap().rels.clone();
    change(&mut rels[at]);
    set_rows(doc, rels);
}

/// Each is refused by the reader, whoever wrote the package, and by the writer.
#[test]
fn what_is_no_document_and_no_address_of_a_copied_object_is_refused() {
    type Change = Box<dyn Fn(&mut Document)>;
    let part = |change: fn(&mut Part)| -> Change { Box::new(move |doc| change_part(doc, 0, &change)) };
    let rel = |at: usize, change: fn(&mut Rel)| -> Change { Box::new(move |doc| change_row(doc, at, &change)) };
    let cases: Vec<(&str, Change)> = vec![
        ("a macro project by its type", part(|part| part.media_type = Arc::from("application/vnd.ms-office.vbaProject"))),
        ("a part of another role", part(|part| part.role = PartRole::Other)),
        ("a name outside the folder of the objects", part(|part| part.name = Arc::from("/visio/vbaProject.bin"))),
        ("a name that climbs out of the folder", part(|part| part.name = Arc::from("/visio/embeddings/../document.xml"))),
        (
            "a document with a relationship of its own",
            part(|part| part.rels = Arc::new(vec![row("rId1", "image", "/visio/media/image1.png", false)])),
        ),
        ("a document that no shape leads to", Box::new(|doc| doc.parts.push(document("/visio/embeddings/more.bin", b"more")))),
        ("a relationship to a document that is not there", rel(0, |row| row.target = Arc::from("/visio/embeddings/none.bin"))),
        ("a relationship that no shape names", rel(2, |row| row.id = Arc::from("rId9"))),
        (
            "two relationships of one Id",
            Box::new(|doc| {
                let mut rels = doc.vsdx.as_ref().unwrap().rels.clone();
                rels.push(rels[0].clone());
                set_rows(doc, rels);
            }),
        ),
        ("a relationship of another part", rel(0, |row| row.source = Arc::from("/visio/pages/page1.xml"))),
        ("a relationship of a kind that is no object", rel(2, |row| row.kind = Arc::from(format!("{OD}/hyperlink")))),
        ("a control", rel(0, |row| row.kind = Arc::from("http://schemas.microsoft.com/office/2006/relationships/activeXControlBinary"))),
        ("a held picture by its relationship", rel(0, |row| row.kind = Arc::from(format!("{OD}/image")))),
        ("an address with a line break", rel(2, |row| row.target = Arc::from("file:///C:/a\nb"))),
        ("an address that is too long", rel(2, |row| row.target = Arc::from("a".repeat(MAX_ADDRESS_BYTES + 1)))),
        (
            "a windows part",
            Box::new(|doc| {
                let held =
                    VsdxHeld { windows: Some(Arc::new(raw_element(&parse(b"<Windows/>").unwrap()))), ..(**doc.vsdx.as_ref().unwrap()).clone() };
                doc.vsdx = Some(Arc::new(held));
            }),
        ),
    ];
    for (what, change) in cases {
        let mut f = with_objects();
        change(&mut f.document);
        let e = fragment::encode(&f).expect_err(what);
        assert!(!e.to_string().is_empty(), "{what}");
        assert!(decode(&hostile(&f.document)).is_err(), "{what} is read");
    }
}

#[test]
fn the_web_page_s_copy_shows_pictures_alone() {
    let mut f = with_objects();
    f.source = Some("/home/a/plan.diacraft".to_owned());
    let web = fragment::for_web_page(&fragment::encode(&f).unwrap()).unwrap();
    let back = decode(&web).unwrap();
    assert!(back.source.is_none() && back.document.parts.is_empty() && back.document.vsdx.is_none());
    let shapes: Vec<Shape> = back.document.pages.iter().flat_map(|page| page.shapes.walk()).map(|(shape, _)| (**shape).clone()).collect();
    let shown = shapes.iter().filter_map(|shape| shape.foreign.as_ref());
    assert_eq!(shown.map(|data| (data.picture.is_some(), data.rel_id.is_none())).collect::<Vec<_>>(), [(true, true); 4]);
    assert!(shapes.iter().all(|shape| shape.rel_source().is_none()));
    for secret in [PLAN, "document1.docx", "oleObject1.bin"] {
        assert!(!web.windows(secret.len()).any(|bytes| bytes == secret.as_bytes()), "{secret}");
    }
}

/// An object with no picture shows nothing without its document.
#[test]
fn a_web_page_is_given_no_copy_of_an_object_without_a_picture() {
    let mut f = with_objects();
    let page = Arc::make_mut(f.document.pages.get_mut(0).unwrap());
    let first = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    Arc::make_mut(first.foreign.as_mut().unwrap()).picture = None;
    let bytes = fragment::encode(&f).unwrap();
    assert!(decode(&bytes).is_ok());
    assert!(matches!(fragment::for_web_page(&bytes), Err(FragmentError::Unknown(_))));
}
