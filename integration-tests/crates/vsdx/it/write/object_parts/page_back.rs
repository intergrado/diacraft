//! A page that an undo brings back while a copy of it is in the file, by the writer alone: each shape leads to its own
//! document, picture or address, whatever was deleted and saved in between and wherever a picture put into the page lies, and the save after that has nothing to write.
//!
//! What a shape leads to is read in the package: the row that its `ForeignData` names, the type of the row, and what is at its target.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Media, Page, RawAttrs, RawNode, Shape, ShapeList, ShapeType};
use diacraft_testkit::embedded_documents::{FIRST, SECOND, document, documents, metafile, object, package_type, rectangle};
use diacraft_testkit::package::{DIR, OD, PageSpec, Pkg, VsdxBuilder};

use crate::support::saved::{Saved, from_the_model, with_a_copy, with_shapes};
use crate::write::model::model_writer::{PAGE1, package};

/// The picture put into the page: its bytes, and the `ID` of its shape.
const NEW: &[u8] = b"\x89PNG\r\n\x1a\n the new picture";
const NEW_ID: u32 = 20;

/// The width of the picture of the file that belongs to no document.
const LOOSE_WIDE: i32 = 90;

const ADDRESS: &str = "file:///C:/Users/ann/plan.docx";

/// What the drawing holds in one save after another.
const WAYS: [&[Holds]; 9] = [
    &[Holds::Both, Holds::Copy, Holds::Both],
    &[Holds::Copy, Holds::Both],
    &[Holds::Both, Holds::Copy, Holds::Both, Holds::Copy, Holds::Both],
    &[Holds::Both, Holds::Page, Holds::Both],
    &[Holds::Both, Holds::Neither, Holds::Both],
    &[Holds::Both, Holds::Copy, Holds::Neither, Holds::Copy, Holds::Both],
    &[Holds::Both, Holds::Page, Holds::Neither, Holds::Page, Holds::Both],
    // The copy goes as the page comes back: the file alone says what the copy led to.
    &[Holds::Copy, Holds::Page],
    &[Holds::Both, Holds::Copy, Holds::Page, Holds::Both],
];

/// The first page of a drawing: its shapes, its rows, and the parts of the file, the two documents among them.
struct First {
    shapes: String,
    rows: Vec<(&'static str, String, &'static str)>,
    parts: Pkg,
}

/// Which of the page and its copy the drawing holds as it is saved.
#[derive(Clone, Copy, Debug)]
enum Holds {
    Both,
    Page,
    Copy,
    Neither,
}

/// Where the picture put into the page lies among its shapes.
#[derive(Clone, Copy, Debug)]
enum Put {
    None,
    Behind,
    InFront,
}

fn kind(last: &str) -> String {
    format!("{OD}{last}")
}

/// A shape of `Type` `Foreign` that shows a picture of the file through the relationship `rel`.
fn picture(id: u32, rel: &str) -> String {
    object(id, rel).replace(r#"ForeignType="Object" ObjectType="2""#, r#"ForeignType="EnhMetaFile""#)
}

fn two_documents() -> First {
    First {
        shapes: format!("{}{}", object(5, "rId1"), object(6, "rId2")),
        rows: vec![("rId1", package_type(), "../embeddings/document1.docx"), ("rId2", package_type(), "../embeddings/document2.docx")],
        parts: documents(),
    }
}

/// [`two_documents`] with shape 5, of the markup `shape`, leading to `target` by a row of the type `kind`.
fn beside_a_document(shape: String, kind: String, target: &'static str) -> First {
    let mut first = two_documents();
    first.shapes = format!("{shape}{}", object(6, "rId2"));
    first.rows[0] = ("rId1", kind, target);
    first
}

/// The file of `first`, and a second page of one rectangle.
fn file_of(first: &First) -> Saved {
    let mut parts = first.parts.clone();
    let mut page = PageSpec::new(1, "First").shapes(&format!("{}{}", first.shapes, rectangle(7)));
    for (id, kind, target) in &first.rows {
        if target.starts_with("file:") {
            parts = parts.rel_external(PAGE1, id, kind, target);
        } else {
            page = page.rel(id, kind, target);
        }
    }
    Saved::opened(VsdxBuilder::new().page(page).page(PageSpec::new(2, "Other").shapes(&rectangle(8))).with(parts).build())
}

/// `doc` with a picture inserted from a file, which names no relationship, on its first page.
fn with_a_picture(doc: &Document, put: Put) -> Document {
    let mut shape = Shape::new(NEW_ID);
    shape.kind = ShapeType::Foreign;
    let media = Media { part: Arc::from(format!("{DIR}/media/new.png")), content_type: Arc::from("image/png"), bytes: Arc::from(NEW) };
    let attrs = RawAttrs::from_pairs([("ForeignType", "Bitmap")]);
    shape.foreign = Some(Arc::new(ForeignData { attrs, picture: Some(Arc::new(media)), ..ForeignData::default() }));
    with_shapes(doc, 0, |shapes| {
        let mut all: Vec<Arc<Shape>> = shapes.iter().cloned().collect();
        match put {
            Put::None => {}
            Put::Behind => all.insert(0, Arc::new(shape)),
            Put::InFront => all.push(Arc::new(shape)),
        }
        *shapes = ShapeList::from_vec(all);
    })
}

/// The drawing `whole`, of the page, another and the copy, as it holds them.
fn holding(whole: &Document, holds: Holds) -> Document {
    let mut out = whole.clone();
    if matches!(holds, Holds::Page | Holds::Neither) {
        out.pages.remove(2).unwrap();
    }
    if matches!(holds, Holds::Copy | Holds::Neither) {
        out.pages.remove(0).unwrap();
    }
    out
}

/// The relationship id that a shape names: that of its `ForeignData`, read or kept as it was written.
fn id_of(shape: &Shape) -> Option<String> {
    let kept = || {
        shape.passthrough.iter().find_map(|placed| match &placed.node {
            RawNode::Element(data) if &*data.name == "ForeignData" => data.children.iter().find_map(|child| match child {
                RawNode::Element(rel) if &*rel.name == "Rel" => rel.attrs.get("r:id").map(str::to_owned),
                _ => None,
            }),
            _ => None,
        })
    };
    shape.foreign.as_ref().map_or_else(kept, |foreign| foreign.rel_id.as_deref().map(str::to_owned))
}

/// The relationship id of each shape of the page `name` that shows something, as `doc` has it.
fn ids(doc: &Document, name: &str) -> BTreeMap<u32, Option<String>> {
    let page = doc.pages.iter().find(|page| &*page.name == name).unwrap_or_else(|| panic!("no page {name}"));
    let shown = page.shapes.walk().filter(|(shape, _)| shape.foreign.is_some() || id_of(shape).is_some());
    shown.map(|(shape, _)| (shape.id, id_of(shape))).collect()
}

/// In words, which of the parts of these tests `bytes` are.
fn named(bytes: &[u8]) -> String {
    let documents = [FIRST, SECOND].into_iter().find(|text| bytes == document(text)).map(str::to_owned);
    let pictures = || [50, 60, LOOSE_WIDE].into_iter().find(|wide| bytes == metafile(*wide)).map(|wide| format!("picture {wide}"));
    documents.or_else(pictures).unwrap_or_else(|| if bytes == NEW { "the new picture".to_owned() } else { format!("{} bytes", bytes.len()) })
}

/// What each shape of the page `name` that shows something leads to in the file.
fn leads(bytes: &[u8], name: &str) -> BTreeMap<u32, String> {
    let (doc, _) = crate::read_ok(bytes);
    let package = package(bytes);
    let part = doc.pages.iter().find(|page| &*page.name == name).and_then(|page| page.part_name.clone()).unwrap_or_else(|| panic!("no page {name}"));
    let rels = package.rels(&part).unwrap();
    let lead = |id: Option<String>| {
        let Some(row) = id.and_then(|id| rels.get(&id).cloned()) else { return "nothing".to_owned() };
        let what = match row.target.as_deref() {
            Some(target) => package.part(target).map_or_else(|| format!("no part {target}"), named),
            None => row.target_raw.clone(),
        };
        format!("{} {what}", row.ty.rsplit('/').next().unwrap_or_default())
    };
    ids(&doc, name).into_iter().map(|(shape, id)| (shape, lead(id))).collect()
}

/// Every way of [`WAYS`], with no new picture and with one behind the shapes of the page and in front of them: after each save each shape of the page and of its copy leads where `first` says that the
/// shapes 5 and 6 do, and a save after the last writes the same bytes.
#[track_caller]
fn assert_each_way(first: &First, wanted: [&str; 2]) {
    for put in [Put::None, Put::Behind, Put::InFront] {
        let file = file_of(first);
        let whole = with_a_copy(&with_a_picture(&file.document, put));
        let mut expected: BTreeMap<u32, String> = [5, 6].into_iter().zip(wanted.map(str::to_owned)).collect();
        if !matches!(put, Put::None) {
            expected.insert(NEW_ID, "image the new picture".to_owned());
        }
        for way in WAYS {
            let mut saved = Saved { bytes: file.bytes.clone(), document: file.document.clone() };
            for (at, holds) in way.iter().enumerate() {
                let doc = holding(&whole, *holds);
                saved = saved.save(&doc);
                for page in doc.pages.iter().filter(|page| &*page.name != "Other") {
                    assert_eq!(leads(&saved.bytes, &page.name), expected, "{put:?}, {way:?}, save {at}: the page {}", page.name);
                }
            }
            let last = holding(&whole, way[way.len() - 1]);
            assert!(saved.save(&last).bytes == saved.bytes, "{put:?}, {way:?}: a save with no edit writes the same bytes");
        }
    }
}

// ---- each kind of thing that a shape leads to -------------------------------------------------------------------------------------

#[test]
fn the_documents_of_a_page_that_comes_back_beside_its_copy_are_its_own() {
    assert_each_way(&two_documents(), ["package FIRST-SECRET", "package SECOND-SECRET"]);
}

#[test]
fn a_document_in_a_group_of_a_page_that_comes_back_is_its_own() {
    let mut first = two_documents();
    first.shapes = format!(r#"<Shape ID="9" Type="Group"><Shapes>{}{}</Shapes></Shape>{}"#, object(5, "rId1"), rectangle(10), object(6, "rId2"));
    assert_each_way(&first, ["package FIRST-SECRET", "package SECOND-SECRET"]);
}

#[test]
fn two_documents_with_one_icon_are_not_taken_for_each_other() {
    let mut first = two_documents();
    let icon = format!("{DIR}/embeddings/document3.docx");
    first.rows[1].2 = "../embeddings/document3.docx";
    // The second document again under another name, with the picture of the first.
    first.parts = first.parts.part_without_override(&icon, document(SECOND)).rel(&icon, "rId1", &kind("image"), "../media/image1.emf");
    assert_each_way(&first, ["package FIRST-SECRET", "package SECOND-SECRET"]);
}

#[test]
fn the_pictures_of_a_page_that_comes_back_beside_its_copy_are_not_exchanged() {
    let mut first = two_documents();
    first.shapes = format!("{}{}", picture(5, "rId1"), picture(6, "rId2"));
    first.rows = vec![("rId1", kind("image"), "../media/image1.emf"), ("rId2", kind("image"), "../media/image2.emf")];
    assert_each_way(&first, ["image picture 50", "image picture 60"]);
}

#[test]
fn a_picture_beside_a_document_is_its_own() {
    let mut first = beside_a_document(picture(5, "rId1"), kind("image"), "../media/loose.emf");
    first.parts = first.parts.part_without_override(&format!("{DIR}/media/loose.emf"), metafile(LOOSE_WIDE));
    assert_each_way(&first, ["image picture 90", "package SECOND-SECRET"]);
}

#[test]
fn a_linked_object_keeps_its_address() {
    assert_each_way(&beside_a_document(object(5, "rId1"), kind("oleObject"), ADDRESS), [&format!("oleObject {ADDRESS}"), "package SECOND-SECRET"]);
}

#[test]
fn a_linked_picture_keeps_its_address() {
    assert_each_way(&beside_a_document(picture(5, "rId1"), kind("image"), ADDRESS), [&format!("image {ADDRESS}"), "package SECOND-SECRET"]);
}

#[test]
fn an_object_kept_as_markup_is_its_own() {
    let kept = object(5, "rId1").replace(r#"Type="Foreign""#, r#"Type="Shape""#);
    assert_each_way(&beside_a_document(kept, package_type(), "../embeddings/document1.docx"), ["package FIRST-SECRET", "package SECOND-SECRET"]);
}

// ---- the ids of a new part ---------------------------------------------------------------------------------------------------------

/// `doc` with a copy of the page `from`, named `name`, as the program makes one.
fn with_a_copy_of(doc: &Document, from: &str, (id, name): (u32, &str)) -> Document {
    let mut out = doc.clone();
    let mut copy = Page::clone(doc.pages.iter().find(|page| &*page.name == from).unwrap());
    (copy.id, copy.name) = (id, Arc::from(name));
    copy.name_u = Some(Arc::clone(&copy.name));
    copy.leave_package();
    out.pages.push(Arc::new(copy));
    out
}

#[test]
fn a_new_picture_behind_the_shapes_of_a_copied_page_takes_no_id_that_one_of_them_names() {
    let linked = beside_a_document(object(5, "rId1"), kind("oleObject"), ADDRESS);
    for first in [two_documents(), linked] {
        let file = file_of(&first);
        let whole = with_a_copy_of(&with_a_copy(&with_a_picture(&file.document, Put::Behind)), "Copy", (8, "Copy of the copy"));
        let into = file.save(&whole);
        for saved in [&into, &from_the_model(&whole)] {
            let (read, _) = crate::read_ok(&saved.bytes);
            for name in ["Copy", "Copy of the copy"] {
                let (file, drawing) = (ids(&read, name), ids(&whole, name));
                assert_eq!([&file[&5], &file[&6]], [&drawing[&5], &drawing[&6]], "{name}: the ids in the file, {file:?}, are those of the drawing");
            }
        }
        // The file says what the drawing says, so there is nothing to write, and an edit of another shape is saved.
        assert!(into.save(&whole).bytes == into.bytes, "a save with no edit writes the same bytes");
        let moved = with_shapes(&whole, 1, |shapes| {
            let mut copy = Shape::clone(shapes.get(0).unwrap());
            copy.name = Some(Arc::from("moved"));
            shapes.set(0, Arc::new(copy)).unwrap();
        });
        let edited = into.save(&moved);
        assert_eq!(leads(&edited.bytes, "Copy"), leads(&into.bytes, "Copy"));
    }
}

#[test]
fn a_row_that_no_shape_names_comes_back_with_its_page_though_a_new_picture_wants_an_id() {
    let mut first = two_documents();
    let loose = format!("{DIR}/embeddings/loose.docx");
    first.rows.push(("rId3", package_type(), "../embeddings/loose.docx"));
    first.parts = first.parts.part_without_override(&loose, document("LOOSE-BYTES"));
    let file = file_of(&first);
    let whole = with_a_picture(&file.document, Put::Behind);
    let mut gone = whole.clone();
    gone.pages.remove(0).unwrap();
    let back = file.save(&gone).save(&whole);
    let (doc, _) = crate::read_ok(&back.bytes);
    let rels = package(&back.bytes).rels(doc.pages.get(0).unwrap().part_name.as_deref().unwrap()).unwrap();
    let target = rels.get("rId3").and_then(|row| row.target.clone());
    assert_eq!(target.as_deref(), Some(&*loose), "{:?}", rels.items);
    assert_eq!(leads(&back.bytes, "First")[&NEW_ID], "image the new picture");
}

#[test]
fn the_copy_of_a_copy_that_says_no_part_has_the_documents_that_the_file_gives_the_first_copy() {
    // A drawing kept by a version that knew no source of an object: only the file says where the ids of the first copy lead.
    let silent = |doc: &Document, at: usize| {
        with_shapes(doc, at, |shapes| {
            for n in 0..shapes.len() {
                let mut shape = Shape::clone(shapes.get(n).unwrap());
                shape.set_rel_source(None);
                shapes.set(n, Arc::new(shape)).unwrap();
            }
        })
    };
    let file = file_of(&two_documents());
    let copied = holding(&with_a_copy(&file.document), Holds::Copy);
    let saved = file.save(&copied);
    let twice = with_a_copy_of(&silent(&copied, 1), "Copy", (8, "Copy of the copy"));
    let again = saved.save(&silent(&twice, 2));
    let wanted: BTreeMap<u32, String> = [(5, "package FIRST-SECRET".to_owned()), (6, "package SECOND-SECRET".to_owned())].into();
    assert_eq!(leads(&again.bytes, "Copy of the copy"), wanted);
    assert_eq!(leads(&again.bytes, "Copy"), wanted);
}

#[test]
fn a_picture_that_the_drawing_holds_whole_is_not_taken_for_the_object_whose_row_has_its_id() {
    let file = file_of(&two_documents());
    // Shape 6 shows a picture that was read under the `Id` that the row of the first document has now.
    let whole = with_shapes(&file.document, 0, |shapes| {
        let at = shapes.iter().position(|shape| shape.id == 6).unwrap();
        let media = Media { part: Arc::from(format!("{DIR}/media/new.png")), content_type: Arc::from("image/png"), bytes: Arc::from(NEW) };
        let (attrs, rel_id) = (RawAttrs::from_pairs([("ForeignType", "Bitmap")]), Some(Arc::from("rId1")));
        let mut shape = Shape::clone(shapes.get(at).unwrap());
        shape.foreign = Some(Arc::new(ForeignData { attrs, rel_id, picture: Some(Arc::new(media)), ..ForeignData::default() }));
        shapes.set(at, Arc::new(shape)).unwrap();
    });
    let mut gone = whole.clone();
    gone.pages.remove(0).unwrap();
    let wanted: BTreeMap<u32, String> = [(5, "package FIRST-SECRET".to_owned()), (6, "image the new picture".to_owned())].into();
    assert_eq!(leads(&file.save(&gone).save(&whole).bytes, "First"), wanted);
}
