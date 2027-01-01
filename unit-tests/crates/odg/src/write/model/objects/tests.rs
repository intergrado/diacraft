use diacraft_doc::{Shape, ShapeList, ShapeType};

use super::*;

/// The part of the page of [`holding`], and the embedding its shapes name.
const PAGE_PART: &str = "/visio/pages/page1.xml";
const OBJECT_PART: &str = "/visio/embeddings/oleObject1.bin";

/// A compound file as R9 asks one to be: the header, and a root entry of the class.
pub(crate) fn compound(class: [u8; 16]) -> Vec<u8> {
    let mut bytes = vec![0u8; 1536];
    bytes[..8].copy_from_slice(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
    bytes[0x1A..0x1C].copy_from_slice(&3u16.to_le_bytes());
    bytes[0x1C..0x1E].copy_from_slice(&0xFFFEu16.to_le_bytes());
    bytes[0x1E..0x20].copy_from_slice(&9u16.to_le_bytes());
    bytes[0x30..0x34].copy_from_slice(&1u32.to_le_bytes());
    // Sector 1 starts at 1024: the root entry.
    bytes[1024 + 0x42] = 5;
    bytes[1024 + 0x50..1024 + 0x60].copy_from_slice(&class);
    bytes
}

/// V1 of the spec: the class of a compound file is the root's CLSID, written as the number it is and not as its bytes.
#[test]
fn the_class_of_a_compound_file_is_its_roots_clsid_in_the_form_writes() {
    let class = [0xDE, 0xC0, 0xA0, 0xD1, 0x01, 0x00, 0x00, 0x40, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0xBE, 0xEF];
    assert_eq!(compound_class(&compound(class)), Some(Some("D1A0C0DE-0001-4000-8000-00000000BEEF".to_owned())));
    assert_eq!(compound_class(&compound([0; 16])), Some(None), "a null class is left out");
    // Not a compound file: a ZIP, a short file, a header with the wrong shift for its version, a directory sector past the end, a root entry of another type.
    let mut bad = compound(class);
    assert!(compound_class(b"PK\x03\x04").is_none() && compound_class(&bad[..511]).is_none());
    bad[0x1E] = 12;
    assert!(compound_class(&bad).is_none(), "version 3 with sector shift 12");
    let mut far = compound(class);
    far[0x30..0x34].copy_from_slice(&99u32.to_le_bytes());
    assert!(compound_class(&far).is_none(), "a directory sector past the end");
    let mut kind = compound(class);
    kind[1024 + 0x42] = 2;
    assert!(compound_class(&kind).is_none(), "a root entry of another type");
}

/// A target is resolved from the folder of its source, `..` and `.` taken out, and an absolute one as it is; a path that leaves the root is none.
#[test]
fn a_relationship_target_is_resolved_from_the_folder_of_its_source() {
    assert_eq!(resolve("/visio/pages/page1.xml", "../embeddings/oleObject1.bin").as_deref(), Some("/visio/embeddings/oleObject1.bin"));
    assert_eq!(resolve("/visio/pages/page1.xml", "/visio/embeddings/a.bin").as_deref(), Some("/visio/embeddings/a.bin"));
    assert_eq!(resolve("/visio/pages/page1.xml", "./x.bin").as_deref(), Some("/visio/pages/x.bin"));
    assert_eq!(resolve("/visio/pages/page1.xml", "../../../x.bin"), None);
}

/// A drawing with `objects` object shapes on one page, each naming the same embedded compound file by the last of `more` + 1 relationships of the page.
fn holding(objects: u32, more: u32) -> Document {
    use diacraft_doc::{ForeignData, Media, Page, Rel, SharedVec, VsdxHeld};
    const PAGE: &str = "/visio/pages/page1.xml";
    let rel = |source: &str, id: String, kind: &str, target: &str| Rel {
        source: source.into(),
        id: id.into(),
        kind: format!("http://schemas.openxmlformats.org/officeDocument/2006/relationships/{kind}").into(),
        target: target.into(),
        external: false,
    };
    let mut rels: Vec<Rel> = (0..more).map(|n| rel(PAGE, format!("rId{n}"), "image", "../media/x.png")).collect();
    rels.push(rel(PAGE, "rIdObject".to_owned(), "oleObject", "../embeddings/oleObject1.bin"));
    let mut doc = Document::new_blank();
    doc.parts = SharedVec::from_vec(vec![Arc::new(Part {
        format: Format::Vsdx,
        name: "/visio/embeddings/oleObject1.bin".into(),
        media_type: "application/vnd.openxmlformats-officedocument.oleObject".into(),
        role: PartRole::Embedding,
        manifest: RawAttrs::new(),
        rels: Arc::new(vec![rel("/visio/embeddings/oleObject1.bin", "rId1".to_owned(), "image", "../media/image1.png")]),
        bytes: compound([0; 16]).into(),
    })]);
    doc.vsdx = Some(Arc::new(VsdxHeld { rels, ..VsdxHeld::default() }));
    let mut page = Page::new(0, "Page");
    page.part_name = Some(PAGE.into());
    for id in 1..=objects {
        let mut shape = Shape::new(id);
        shape.kind = ShapeType::Foreign;
        let picture = Media { part: "media/image1.png".into(), content_type: "image/png".into(), bytes: Arc::from(&b"\x89PNG\r\n\x1a\ndata"[..]) };
        shape.foreign = Some(Arc::new(ForeignData {
            attrs: RawAttrs::from_pairs([("ForeignType", "Object")]),
            rel_id: Some("rIdObject".into()),
            picture: Some(Arc::new(picture)),
            ..ForeignData::default()
        }));
        page.shapes.push(Arc::new(shape));
    }
    doc.pages = SharedVec::from_vec(vec![Arc::new(page)]);
    doc
}

/// Each object of a page is carried under a number of its own, and the walks of the relationships and of the parts are charged once for the save: a drawing with a thousand more
/// relationships costs two thousand steps more (one walk finds the objects, one the parts that other relationships still reach), whatever the number of objects.
#[test]
fn the_carried_objects_of_a_page_walk_the_relationships_twice_in_all_and_charged() {
    let made = |objects: u32, more: u32| {
        let mut work = WriteWork::default();
        let carried = carry(&holding(objects, more), &mut work).unwrap().unwrap();
        let names: Vec<String> = carried.doc.parts.iter().filter(|p| p.format == Format::Odf).map(|p| p.name.to_string()).collect();
        assert_eq!(names.len(), 2 * objects as usize, "{names:?}");
        for n in 1..=objects {
            assert!(names.contains(&format!("Object {n}")), "{names:?}");
        }
        work.cells_compared
    };
    let few = made(20, 0);
    let many = made(20, 1000);
    assert!(many >= few + 2000 && many < few + 3000, "{few} steps, and {many} with a thousand more relationships");
}

/// The drawing of one object of [`holding`], with a copy of its page after it, whose shape says the part of the page it was copied from. `change` is given the page and its copy.
fn with_a_copy(change: impl FnOnce(&mut diacraft_doc::Page, &mut diacraft_doc::Page)) -> Document {
    let mut doc = holding(1, 0);
    let mut page = diacraft_doc::Page::clone(doc.pages.get(0).unwrap());
    let mut copy = diacraft_doc::Page::new(1, "Copy");
    let mut shape = Shape::clone(page.shapes.get(0).unwrap());
    shape.set_rel_source(Some(PAGE_PART));
    copy.shapes.push(Arc::new(shape));
    change(&mut page, &mut copy);
    doc.pages = diacraft_doc::SharedVec::from_vec(vec![Arc::new(page), Arc::new(copy)]);
    doc
}

/// Changes the one shape of a page.
fn edit_shape(page: &mut diacraft_doc::Page, edit: impl FnOnce(&mut Shape)) {
    let mut shape = Shape::clone(page.shapes.get(0).unwrap());
    edit(&mut shape);
    page.shapes = ShapeList::from_vec(vec![Arc::new(shape)]);
}

fn holds_the_embedding(doc: &Document) -> bool {
    doc.parts.iter().any(|part| &*part.name == OBJECT_PART)
}

/// What the save keeps of the VSDX data: whether the relationship and whether the embedding, by the model that is written and by [`without_carried`], which must say the same.
fn kept(doc: &Document) -> (bool, bool) {
    let carried = carry(doc, &mut WriteWork::default()).unwrap().unwrap();
    assert_eq!(carried.doc.parts.iter().filter(|part| part.format == Format::Odf).count() % 2, 0);
    let written = (carried.rels.is_empty(), holds_the_embedding(&carried.doc));
    let without = without_carried(doc, &mut WriteWork::default()).unwrap().unwrap();
    assert_eq!((!without.vsdx.as_ref().unwrap().rels.is_empty(), holds_the_embedding(&without)), written);
    written
}

/// A relationship goes with its part when frames stand for every shape that names it, and stays with it while a shape without a frame does: one of a background page, whether the page has the part or
/// is a copy, one that is no carried object, one that names it in its kept markup or in another letter case, and one of a master.
#[test]
fn a_relationship_that_a_shape_without_a_frame_names_stays_with_its_part() {
    assert_eq!(kept(&with_a_copy(|_, _| {})), (false, false), "both shapes have a frame");
    let foreign = |shape: &mut Shape, edit: fn(&mut diacraft_doc::ForeignData)| edit(Arc::make_mut(shape.foreign.as_mut().unwrap()));
    let respelled = with_a_copy(|_, copy| edit_shape(copy, |s| foreign(s, |f| f.rel_id = Some("RIDOBJECT".into()))));
    assert_eq!(kept(&respelled), (false, false), "a frame by either spelling");
    let named = [
        ("the page is a background page", with_a_copy(|page, _| page.background = true)),
        ("the copy is a background page", with_a_copy(|_, copy| copy.background = true)),
        ("the copy's shape shows no picture", with_a_copy(|_, copy| edit_shape(copy, |s| foreign(s, |f| f.picture = None)))),
        (
            "the background page spells the id its own way",
            with_a_copy(|page, _| {
                page.background = true;
                edit_shape(page, |s| foreign(s, |f| f.rel_id = Some("RIDOBJECT".into())));
            }),
        ),
        (
            "the copy's shape names it in markup",
            with_a_copy(|_, copy| {
                edit_shape(copy, |s| {
                    s.kind = ShapeType::Shape;
                    s.foreign = None;
                    s.passthrough.push(0, element("Rel", &[("r:id", "rIdObject")]));
                });
            }),
        ),
    ];
    for (what, doc) in named {
        assert_eq!(kept(&doc), (true, true), "{what}");
    }
    let mut of_a_master = with_a_copy(|_, _| {});
    let master = diacraft_doc::Master { id: 1, shapes: of_a_master.pages.get(1).unwrap().shapes.clone(), ..diacraft_doc::Master::default() };
    of_a_master.masters.push(Arc::new(master));
    assert_eq!(kept(&of_a_master), (true, true), "a master's shape says the page's part");
    // Nothing of the drawing names it by another part.
    let elsewhere = with_a_copy(|_, copy| {
        copy.background = true;
        edit_shape(copy, |s| s.set_rel_source(Some("/visio/pages/page9.xml")));
    });
    assert_eq!(kept(&elsewhere), (false, false), "the part the shape means is another");
}

/// A frame stands for the `Rel` of its shape alone: what the shape names besides, in the markup it keeps, stays with its part.
#[test]
fn what_the_shape_of_a_frame_names_besides_its_object_stays() {
    const OTHER: &str = "/visio/embeddings/oleObject2.bin";
    let mut doc = holding(2, 0);
    let mut part = Part::clone(doc.parts.get(0).unwrap());
    part.name = OTHER.into();
    doc.parts.push(Arc::new(part));
    let held = Arc::make_mut(doc.vsdx.as_mut().unwrap());
    let mut row = held.rels[0].clone();
    (row.id, row.target) = ("rIdOther".into(), "../embeddings/oleObject2.bin".into());
    held.rels.push(row);
    let with = |doc: &Document, first_names_it: bool| {
        let mut doc = doc.clone();
        let mut page = diacraft_doc::Page::clone(doc.pages.get(0).unwrap());
        let mut shapes: Vec<Arc<Shape>> = page.shapes.iter().cloned().collect();
        Arc::make_mut(Arc::make_mut(&mut shapes[1]).foreign.as_mut().unwrap()).rel_id = Some("rIdOther".into());
        if first_names_it {
            Arc::make_mut(&mut shapes[0]).passthrough.push(0, element("Rel", &[("r:id", "rIdOther")]));
        }
        page.shapes = ShapeList::from_vec(shapes);
        doc.pages = diacraft_doc::SharedVec::from_vec(vec![Arc::new(page)]);
        let carried = carry(&doc, &mut WriteWork::default()).unwrap().unwrap();
        let mut held: Vec<String> = carried.doc.parts.iter().filter(|part| part.format == Format::Vsdx).map(|part| part.name.to_string()).collect();
        held.sort();
        (held, carried.rels.len())
    };
    assert_eq!(with(&doc, false), (Vec::new(), 2), "a frame stands for each of the two");
    assert_eq!(with(&doc, true), (vec![OTHER.to_owned()], 1));
}
