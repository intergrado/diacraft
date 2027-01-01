//! What a person deletes is not in the file they save (`docs/commands/file.md`), through the commands: every file is unpacked, and every entry of it,
//! inflated, is looked through for the bytes of the document and not for its name.

mod brought_back;
mod copied_page;
mod native;
mod opendocument;
mod page_back;
mod still_used;

use diacraft_doc::{Document, Shape};
use diacraft_engine::Session;
use diacraft_opc::{Limits, Package};
use diacraft_testkit::embedded_documents::{
    FIRST, SECOND, document, document_part, documents, drawing, object, package_type, page, picture_part, rectangle,
};
use diacraft_testkit::package::{DIR, MasterSpec, OD, PageSpec, VsdxBuilder};
use serde_json::{Value, json};

use crate::io::across::across::png;
use crate::run;
use crate::support::native_common::Dir;

const PAGE1: &str = "/visio/pages/page1.xml";

/// A session with a file of its own on the disk.
struct Desk {
    dir: Dir,
    s: Session,
    name: String,
}

impl Desk {
    /// The file `name` with the bytes `bytes`, opened.
    fn opened(name: &str, bytes: &[u8]) -> Desk {
        let dir = Dir::new();
        let path = dir.write(name, bytes);
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": path }));
        Desk { dir, s, name: name.to_owned() }
    }

    fn run(&mut self, id: &str, params: Value) -> Value {
        run(&mut self.s, id, params)
    }

    /// `file.save`, with nothing said of an object or a part, and the drawing clean after it.
    #[track_caller]
    fn save(&mut self) {
        let answer = self.run("file.save", json!({}));
        self.assert_quiet(&answer);
    }

    /// `file.save_as` to `name`, which the drawing's file is from then on.
    #[track_caller]
    fn save_as(&mut self, name: &str) {
        let path = self.dir.path(name);
        let answer = self.run("file.save_as", json!({ "path": path }));
        self.assert_quiet(&answer);
        self.name = name.to_owned();
    }

    /// The check after the save names no lost part, and no warning speaks of an object or a part.
    #[track_caller]
    fn assert_quiet(&self, answer: &Value) {
        // (A `.diacraft` file saved into itself is not compared with anything.)
        if !answer["checked"].is_null() {
            assert_eq!((&answer["checked"]["done"], &answer["checked"]["classes"]), (&json!(true), &json!([])), "{answer}");
        }
        let warnings = answer["warnings"].as_array().cloned().unwrap_or_default();
        assert!(!warnings.iter().any(|said| ["object", "part"].iter().any(|word| said.as_str().unwrap_or_default().contains(word))), "{answer}");
        assert!(!self.s.is_dirty(), "the drawing is clean after a save");
    }

    fn undo(&mut self) {
        self.run("edit.undo", json!({}));
    }

    fn package(&self) -> Package {
        Package::read(&self.dir.read(&self.name), &Limits::default()).unwrap()
    }

    /// The entries of the file, inflated, that hold `text`: those of a file of any of our types.
    fn holding(&self, text: impl AsRef<[u8]>) -> Vec<String> {
        use diacraft_container::zip::Archive;
        let text = text.as_ref();
        let bytes = self.dir.read(&self.name);
        let mut archive = Archive::read(&bytes, &diacraft_container::Limits::default()).unwrap();
        let mut found = Vec::new();
        for at in 0..archive.entries().len() {
            let entry = archive.entries()[at].name.clone();
            let Ok(data) = archive.inflate(at, &mut diacraft_container::Work::default()) else { continue };
            if data.windows(text.len()).any(|window| window == text) {
                found.push(entry);
            }
        }
        found
    }

    #[track_caller]
    fn assert_gone(&self, text: &str) {
        assert_eq!(self.holding(text), Vec::<String>::new(), "{text} is in {}", self.name);
    }

    #[track_caller]
    fn assert_there(&self, text: &str) {
        assert_eq!(self.holding(text).len(), 1, "{text} is in {:?} of {}", self.holding(text), self.name);
    }

    /// The rows of the first page's part: the `Id` and the target.
    fn rows(&self) -> Vec<(String, String)> {
        let rels = self.package().rels(PAGE1).unwrap();
        let mut rows: Vec<(String, String)> = rels.items.iter().map(|row| (row.id.clone(), row.target_raw.clone())).collect();
        rows.sort();
        rows
    }

    fn doc(&self) -> &Document {
        self.s.document().unwrap()
    }

    /// The document that shape `id` of page `page` shows in the file, opened by another session.
    fn shown_by(&self, page: u32, id: u32) -> Vec<u8> {
        let mut other = Session::isolated();
        run(&mut other, "file.open", json!({ "path": self.dir.path(&self.name) }));
        let doc = other.document().unwrap();
        let page = doc.page(page).unwrap();
        let (shape, _) = page.shapes.walk().find(|(shape, _)| shape.id == id).unwrap_or_else(|| panic!("the page has no shape {id}"));
        let foreign = shape.foreign.as_ref().unwrap_or_else(|| panic!("shape {id} shows nothing"));
        let package = self.package();
        let rels = package.rels(page.part_name.as_deref().unwrap()).unwrap();
        let row =
            rels.items.iter().find(|row| Some(row.id.as_str()) == foreign.rel_id.as_deref()).unwrap_or_else(|| panic!("shape {id} names no row"));
        package.part(row.target.as_deref().unwrap()).unwrap().to_vec()
    }
}

fn d() -> Desk {
    Desk::opened("d.vsdx", &drawing().build())
}

fn picture_shown(doc: &Document, id: u32) -> Option<Vec<u8>> {
    let (shape, _) = doc.pages.get(0)?.shapes.walk().find(|(shape, _)| shape.id == id)?;
    Shape::clone(shape).foreign.and_then(|foreign| foreign.picture.as_ref().map(|media| media.bytes.to_vec()))
}

/// What the file D holds after shape 5 was deleted and it was saved.
#[track_caller]
fn assert_first_gone(desk: &Desk) {
    desk.assert_gone(FIRST);
    desk.assert_there(SECOND);
    let package = desk.package();
    let names: Vec<&str> = package.parts().filter(|name| name.contains("document1") || name.contains("image1")).collect();
    assert_eq!(names, Vec::<&str>::new());
    assert_eq!(desk.rows(), [("rId2".to_owned(), "../embeddings/document2.docx".to_owned())]);
    let was = Package::read(&drawing().build(), &Limits::default()).unwrap();
    for part in [document_part(2), picture_part(2)] {
        assert_eq!(package.part(&part), was.part(&part), "{part}");
    }
}

// ---- what goes --------------------------------------------------------------------------------------------------------------------

#[test]
fn a_deleted_document_is_not_in_the_file_that_is_saved() {
    let mut desk = d();
    desk.run("shape.delete", json!({ "ids": [5] }));
    desk.save();
    assert_first_gone(&desk);
    let bytes = desk.dir.read("d.vsdx");
    desk.save();
    assert_eq!(desk.dir.read("d.vsdx"), bytes, "a second save with no edit writes the same bytes");
    desk.save_as("second.vsdx");
    assert_first_gone(&desk);
    desk.run("shape.delete", json!({ "ids": [6] }));
    desk.save();
    desk.assert_gone(SECOND);
    let package = desk.package();
    assert!(!package.parts().any(|name| name.contains("/embeddings/") || name.contains("/media/")));
}

#[test]
fn a_document_goes_by_a_cut_and_with_its_layer_and_with_its_group() {
    let mut cut = d();
    cut.run("edit.cut", json!({ "ids": [5] }));
    cut.save();
    assert_first_gone(&cut);

    let mut layer = d();
    layer.run("layer.add", json!({ "page": 1, "name": "Letters" }));
    layer.run("layer.assign", json!({ "page": 1, "ids": [5], "layers": ["Letters"] }));
    layer.run("layer.delete", json!({ "page": 1, "layer": "Letters", "shapes": "delete" }));
    layer.save();
    assert_first_gone(&layer);

    let mut group = d();
    let made = group.run("shape.group", json!({ "ids": [5, 7] }))["id"].clone();
    group.save();
    group.assert_there(FIRST);
    group.run("shape.delete", json!({ "ids": [made] }));
    group.save();
    assert_first_gone(&group);
}

#[test]
fn a_document_stays_when_its_group_is_taken_apart_and_when_its_shape_leaves_it() {
    for (command, member) in [("shape.ungroup", false), ("shape.remove_from_group", true)] {
        let mut desk = d();
        let made = desk.run("shape.group", json!({ "ids": [5, 7] }))["id"].clone();
        desk.save();
        desk.run(command, json!({ "ids": [if member { json!(5) } else { made }] }));
        desk.save();
        assert_eq!(desk.shown_by(1, 5), document(FIRST), "{command}");
        desk.assert_there(SECOND);
    }
}

#[test]
fn a_page_and_a_master_take_their_documents_along() {
    let spec = page("").rel("rId9", &package_type(), "../embeddings/loose.docx");
    let loose = documents().part_without_override(&format!("{DIR}/embeddings/loose.docx"), document("LOOSE-BYTES"));
    let builder = VsdxBuilder::new().page(spec).page(PageSpec::new(2, "Page-2").shapes(&rectangle(8))).with(loose);
    let mut desk = Desk::opened("pages.vsdx", &builder.build());
    desk.run("page.delete", json!({ "id": 1 }));
    desk.save();
    for text in [FIRST, SECOND, "LOOSE-BYTES"] {
        desk.assert_gone(text);
    }
    desk.undo();
    desk.save();
    assert_eq!((desk.shown_by(1, 5), desk.shown_by(1, 6)), (document(FIRST), document(SECOND)));

    let master = MasterSpec::new(4, "Letterhead").shapes(&object(5, "rId3")).rel("rId3", &package_type(), "../embeddings/document1.docx");
    let second = PageSpec::new(1, "Page-1").shapes(&object(6, "rId2")).rel("rId2", &package_type(), "../embeddings/document2.docx");
    let mut desk = Desk::opened("master.vsdx", &VsdxBuilder::new().master(master).page(second).with(documents()).build());
    desk.run("master.delete", json!({ "stencil": "document", "masters": ["Letterhead"] }));
    desk.save();
    desk.assert_gone(FIRST);
    desk.assert_there(SECOND);
    desk.undo();
    desk.save();
    desk.assert_there(FIRST);
}

#[test]
fn convert_to_group_lets_the_document_go_though_another_page_has_the_same_id() {
    let one = PageSpec::new(1, "Page-1").shapes(&object(5, "rId1")).rel("rId1", &package_type(), "../embeddings/document1.docx");
    let two = PageSpec::new(2, "Page-2").shapes(&object(6, "rId1")).rel("rId1", &package_type(), "../embeddings/document2.docx");
    let mut desk = Desk::opened("two.vsdx", &VsdxBuilder::new().page(one).page(two).with(documents()).build());
    desk.run("shape.convert_to_group", json!({ "ids": [5], "page": 1 }));
    desk.save();
    desk.assert_gone(FIRST);
    assert_eq!(desk.shown_by(2, 6), document(SECOND));
    desk.undo();
    desk.save();
    assert_eq!(desk.shown_by(1, 5), document(FIRST));
}

#[test]
fn the_address_of_a_linked_file_goes_with_its_shape() {
    let address = "file:///C:/Users/ann/plan.docx";
    let parts = documents().rel_external(PAGE1, "rId3", &format!("{OD}oleObject"), address);
    let mut desk = Desk::opened("link.vsdx", &VsdxBuilder::new().page(page(&object(8, "rId3"))).with(parts).build());
    desk.run("shape.delete", json!({ "ids": [8] }));
    desk.save();
    desk.assert_gone("Users/ann");
    desk.undo();
    desk.save();
    assert!(desk.rows().contains(&("rId3".to_owned(), address.to_owned())), "{:?}", desk.rows());
}

// ---- what stays -------------------------------------------------------------------------------------------------------------------

#[test]
fn a_document_that_no_shape_showed_stays_by_every_way() {
    let loose = format!("{DIR}/embeddings/loose.docx");
    let parts = documents().part_without_override(&loose, document("LOOSE-BYTES"));
    let bytes = VsdxBuilder::new().page(page("").rel("rId9", &package_type(), "../embeddings/loose.docx")).with(parts).build();
    let mut desk = Desk::opened("loose.vsdx", &bytes);
    desk.run("shape.delete", json!({ "ids": [5] }));
    desk.save();
    let check = |desk: &Desk| {
        desk.assert_gone(FIRST);
        assert_eq!(desk.package().part(&loose), Some(&document("LOOSE-BYTES")[..]), "{}", desk.name);
        assert!(desk.rows().contains(&("rId9".to_owned(), "../embeddings/loose.docx".to_owned())), "{}: {:?}", desk.name, desk.rows());
    };
    check(&desk);
    desk.save_as("second.vsdx");
    check(&desk);
    // By way of a .diacraft file, which is opened again.
    desk.save_as("way.diacraft");
    let native = desk.dir.read("way.diacraft");
    let mut other = Desk::opened("way.diacraft", &native);
    other.save_as("third.vsdx");
    assert_eq!(other.package().part(&loose), Some(&document("LOOSE-BYTES")[..]));
}

#[test]
fn a_document_that_two_pages_show_stays_until_the_second_shape_is_deleted() {
    let one = PageSpec::new(1, "Page-1").shapes(&object(5, "rId1")).rel("rId1", &package_type(), "../embeddings/document1.docx");
    let two = PageSpec::new(2, "Page-2").shapes(&object(6, "rId4")).rel("rId4", &package_type(), "../embeddings/document1.docx");
    let mut desk = Desk::opened("shared.vsdx", &VsdxBuilder::new().page(one).page(two).with(documents()).build());
    desk.run("shape.delete", json!({ "ids": [5], "page": 1 }));
    desk.save();
    assert_eq!(desk.shown_by(2, 6), document(FIRST));
    assert_eq!(desk.rows(), []);
    let bytes = desk.dir.read("shared.vsdx");
    let mut again = Desk::opened("shared.vsdx", &bytes);
    again.run("shape.delete", json!({ "ids": [6], "page": 2 }));
    again.save();
    again.assert_gone(FIRST);
    // An undo gives the first page its row again, though the document never left.
    desk.undo();
    desk.save();
    assert_eq!((desk.shown_by(1, 5), desk.shown_by(2, 6)), (document(FIRST), document(FIRST)));
}

// ---- the session keeps it ---------------------------------------------------------------------------------------------------------

#[test]
fn undo_after_any_number_of_saves_brings_the_document_back_and_redo_takes_it_out() {
    for more in [0, 2] {
        let mut desk = d();
        desk.run("shape.delete", json!({ "ids": [5] }));
        desk.save();
        for _ in 0..more {
            desk.run("shape.move", json!({ "ids": [7], "dx": 0.25, "dy": 0.0 }));
            desk.save();
        }
        assert_first_gone(&desk);
        for _ in 0..=more {
            desk.undo();
        }
        desk.save();
        let (package, was) = (desk.package(), Package::read(&drawing().build(), &Limits::default()).unwrap());
        for n in [1, 2] {
            for part in [document_part(n), picture_part(n)] {
                assert_eq!(package.part(&part), was.part(&part), "{part} after {more} more saves");
                assert_eq!(package.content_type(&part), was.content_type(&part), "the type of {part}");
            }
        }
        let row = |n: u32| (format!("rId{n}"), format!("../embeddings/document{n}.docx"));
        assert_eq!(desk.rows(), [row(1), row(2)]);
        assert_eq!(desk.shown_by(1, 5), document(FIRST));
        desk.run("edit.redo", json!({}));
        desk.save();
        assert_first_gone(&desk);
    }
}

#[test]
fn a_picture_that_took_the_objects_number_is_there_after_the_file_is_opened_again() {
    let mut desk = d();
    let red = png(200);
    let path = desk.dir.write("red.png", &red);
    let inserted = desk.run("insert.picture", json!({ "path": path, "page": 1, "x": 5.0, "y": 2.0 }))["id"].as_u64().unwrap();
    desk.run("shape.delete", json!({ "ids": [5] }));
    desk.run("shape.delete", json!({ "ids": [inserted] }));
    desk.save();
    desk.undo();
    desk.save();
    assert!(
        desk.rows().iter().any(|(id, target)| id == "rId1" && target.contains("media")),
        "the picture has the object's number: {:?}",
        desk.rows()
    );
    desk.undo();
    desk.save();
    assert_eq!(desk.shown_by(1, 5), document(FIRST));
    assert_eq!(desk.shown_by(1, 6), document(SECOND));
    let again = Desk::opened("again.vsdx", &desk.dir.read("d.vsdx"));
    assert_eq!(picture_shown(again.doc(), u32::try_from(inserted).unwrap()), Some(red));
}

#[test]
fn a_shape_that_was_cut_is_pasted_with_its_document_after_a_save() {
    let mut desk = d();
    desk.run("edit.cut", json!({ "ids": [5] }));
    desk.save();
    desk.assert_gone(FIRST);
    let pasted = desk.run("edit.paste", json!({ "page": 1 }))["ids"][0].as_u64().unwrap();
    desk.save();
    assert_eq!(desk.shown_by(1, u32::try_from(pasted).unwrap()), document(FIRST));
    desk.assert_there(FIRST);
    desk.run("shape.delete", json!({ "ids": [pasted] }));
    desk.save();
    assert_first_gone(&desk);
}

#[test]
fn a_shape_that_was_cut_is_pasted_with_its_document_after_a_save_as_to_another_type() {
    let mut native = d();
    native.save_as("d.diacraft");
    let bytes = native.dir.read("d.diacraft");
    let mut desk = Desk::opened("d.diacraft", &bytes);
    desk.run("edit.cut", json!({ "ids": [5] }));
    desk.save_as("cut.vsdx");
    desk.assert_gone(FIRST);
    let pasted = desk.run("edit.paste", json!({ "page": 1 }))["ids"][0].as_u64().unwrap();
    desk.save();
    assert_eq!(desk.shown_by(1, u32::try_from(pasted).unwrap()), document(FIRST));
    assert_eq!(desk.shown_by(1, 6), document(SECOND));
    desk.assert_there(FIRST);
    // The paste is one step, and the document goes with it.
    desk.undo();
    desk.save();
    desk.assert_gone(FIRST);
}

#[test]
fn a_save_as_that_leaves_objects_out_does_not_put_a_deleted_document_back() {
    let mut desk = d();
    desk.run("shape.delete", json!({ "ids": [5] }));
    let path = desk.dir.path("less.vsdx");
    desk.run("file.save_as", json!({ "path": path, "drop_objects": true, "drop_macros": true }));
    desk.name = "less.vsdx".to_owned();
    desk.assert_gone(FIRST);
    desk.run("shape.move", json!({ "ids": [7], "dx": 0.25, "dy": 0.0 }));
    desk.save();
    desk.assert_gone(FIRST);
    desk.undo();
    desk.undo();
    desk.save();
    assert_eq!(desk.shown_by(1, 5), document(FIRST));
}

#[test]
fn the_check_says_nothing_of_a_deleted_document_while_others_are_shown() {
    let parts = documents()
        .part(&format!("{DIR}/embeddings/third.bin"), "application/vnd.openxmlformats-officedocument.oleObject", document("THIRD-SECRET"))
        .rel(PAGE1, "rId3", &format!("{OD}oleObject"), "../embeddings/third.bin");
    let bytes = VsdxBuilder::new().page(page(&object(8, "rId3"))).with(parts).build();
    // (Every save of a `Desk` asks that its check found nothing and that no warning speaks of an object or a part.)
    for name in ["d.vsdx", "d.diacraft"] {
        let mut desk = Desk::opened("start.vsdx", &bytes);
        desk.run("shape.delete", json!({ "ids": [5] }));
        desk.save_as(name);
        desk.assert_gone(FIRST);
        desk.assert_there("THIRD-SECRET");
    }
    // The check of a drawing with one object left, and with none.
    let mut desk = Desk::opened("start.vsdx", &bytes);
    for id in [5, 6, 8] {
        desk.run("shape.delete", json!({ "ids": [id] }));
        desk.save();
    }
}
