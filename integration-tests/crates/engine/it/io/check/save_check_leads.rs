//! The check after a save asks where each shape leads: a shape that shows its object still, but whose relationship leads to the preview picture, to the document of another shape, to another address or
//! nowhere, is an object that is missing or differs, though every part of the drawing is in the file. The loss is planted in the file read back ([`check::seams::with_tamper`]).

use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Rel};
use diacraft_engine::Session;
use diacraft_engine::check::{self, Class};
use diacraft_testkit::embedded_documents::{documents, object, package_type, rectangle};
use diacraft_testkit::package::{MasterSpec, OD, PageSpec, VsdxBuilder};
use serde_json::json;

use super::save_check::named;
use crate::run;
use crate::support::native_common::Dir;

const PAGE1: &str = "/visio/pages/page1.xml";
const ADDRESS: &str = "file:///C:/Users/ann/plan.docx";

/// A page of two documents, a linked object and a linked picture, and a copy of the page; the file is saved with both.
fn with_a_copy(dir: &Dir, name: &str) -> Session {
    let shapes = [
        format!(r#"<Shape ID="9" Type="Group"><Shapes>{}</Shapes></Shape>"#, object(5, "rId1")),
        object(6, "rId2"),
        rectangle(7),
        object(12, "rId4"),
        object(13, "rId5").replace(r#"ForeignType="Object" ObjectType="2""#, r#"ForeignType="EnhMetaFile""#),
        // Kept as markup: the `ForeignData` of a shape that is no `Foreign` one.
        object(14, "rId2").replace(r#"Type="Foreign""#, r#"Type="Shape""#),
    ];
    let page = PageSpec::new(1, "First").shapes(&shapes.concat()).rel("rId1", &package_type(), "../embeddings/document1.docx").rel(
        "rId2",
        &package_type(),
        "../embeddings/document2.docx",
    );
    let parts =
        documents().rel_external(PAGE1, "rId4", &format!("{OD}oleObject"), ADDRESS).rel_external(PAGE1, "rId5", &format!("{OD}image"), ADDRESS);
    let master = MasterSpec::new(2, "Holder").shapes(&object(5, "rId1")).rel("rId1", &package_type(), "../embeddings/document1.docx");
    let file = VsdxBuilder::new().master(master).page(page).with(parts).build();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.write(name, &file) }));
    let copy = run(&mut s, "page.duplicate", json!({ "id": 1 }))["id"].clone();
    run(&mut s, "page.rename", json!({ "id": copy, "name": "Copy" }));
    s
}

/// Changes the row that shape `id` of the page or master part `at` (of the pages, then the masters) names in the drawing read back.
fn with_row(doc: &mut Document, at: usize, id: u32, change: impl Fn(&mut Rel)) {
    let lists =
        doc.pages.iter().map(|page| (&page.part_name, &page.shapes)).chain(doc.masters.iter().map(|master| (&master.part_name, &master.shapes)));
    let (part, shapes) = lists.into_iter().nth(at).unwrap();
    let (part, (shape, depth)) = (part.clone().unwrap(), shapes.walk().find(|(shape, _)| shape.id == id).unwrap());
    assert!(depth < MAX_SHAPE_DEPTH);
    // (The shape that is kept as markup shares the row of shape 6.)
    let row = shape.foreign.as_ref().and_then(|foreign| foreign.rel_id.clone()).unwrap_or_else(|| Arc::from("rId2"));
    let held = Arc::make_mut(doc.vsdx.as_mut().unwrap());
    change(held.rels.iter_mut().find(|rel| rel.source == part && rel.id == row).unwrap());
}

fn to_the_preview(row: &mut Rel) {
    row.kind = Arc::from(format!("{OD}image"));
    row.target = Arc::from("../media/image1.emf");
}

fn to_the_other_document(row: &mut Rel) {
    row.target = Arc::from("../embeddings/document2.docx");
}

fn to_no_part(row: &mut Rel) {
    row.target = Arc::from("../embeddings/none.docx");
}

fn to_another_address(row: &mut Rel) {
    row.target = Arc::from("file:///C:/Users/ann/other.docx");
}

/// What `file.save` names when `plant` changes the row of shape `id` at `at` in the file read back.
fn saved_with(name: &str, (at, id): (usize, u32), plant: fn(&mut Rel)) -> Vec<(Class, u64)> {
    let dir = Dir::new();
    let mut s = with_a_copy(&dir, name);
    let said = check::seams::with_tamper(move |doc| with_row(doc, at, id, plant), || run(&mut s, "file.save", json!({})));
    named(&said).0
}

#[test]
fn a_shape_that_leads_elsewhere_in_the_file_is_an_object_that_differs() {
    // The page, its copy, and the master.
    for at in [0, 1, 2] {
        for plant in [to_the_preview, to_the_other_document, to_no_part] {
            assert_eq!(saved_with("d.vsdx", (at, 5), plant), [(Class::Objects, 1)], "page or master {at}");
        }
    }
    assert_eq!(saved_with("d.vsdx", (1, 12), to_another_address), [(Class::Objects, 1)], "a linked object");
    assert_eq!(saved_with("d.vsdx", (1, 13), to_another_address), [(Class::Pictures, 1)], "a linked picture");
}

#[test]
fn each_shape_that_shares_a_row_is_counted_and_one_kept_as_markup_too() {
    assert_eq!(saved_with("d.vsdx", (1, 6), to_the_preview), [(Class::Objects, 2)]);
}

#[test]
pub(crate) fn a_file_of_the_drawing_names_no_object() {
    for name in ["d.vsdx", "d.diacraft", "d.odg"] {
        let dir = Dir::new();
        let mut s = with_a_copy(&dir, "from.vsdx");
        let said = run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let classes = named(&said).0;
        assert!(!classes.iter().any(|(class, _)| matches!(class, Class::Objects | Class::Pictures)), "{name}: {classes:?}");
    }
}

#[test]
fn a_shape_that_leads_elsewhere_in_a_diacraft_file_is_told() {
    let dir = Dir::new();
    let mut s = with_a_copy(&dir, "from.vsdx");
    let plant = |doc: &mut Document| with_row(doc, 0, 5, to_the_preview);
    let said = check::seams::with_tamper(plant, || run(&mut s, "file.save_as", json!({ "path": dir.path("d.diacraft") })));
    // (The copy of the page names the rows of the page it was copied from.)
    assert_eq!(named(&said).0, [(Class::Objects, 2)]);
}
