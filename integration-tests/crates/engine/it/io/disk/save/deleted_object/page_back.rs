//! What an undo brings back leads to its own document, picture or address in the file that is saved then, with a copy of the page in the file or none and a save before the undo or none.
//! Each answer is read in a written package: the row that a shape's `ForeignData` names, its type, and what is at its target.

use std::collections::BTreeMap;

use diacraft_testkit::embedded_documents::metafile;
use diacraft_testkit::package::cell;

use super::*;

const VSDM: &str = "application/vnd.ms-visio.drawing.macroEnabled.main+xml";
const OBJECT_ADDRESS: &str = "file:///C:/Users/ann/plan.docx";
const PICTURE_ADDRESS: &str = "file:///C:/Users/ann/logo.emf";

/// The width of the picture that belongs to no document.
const LOOSE_WIDE: i32 = 90;

/// A page that was deleted and comes back.
const PAGES: [&str; 11] = [
    "copy; save; delete First; save; undo",
    "copy; save; delete First; undo",
    "copy; delete First; undo",
    "copy; delete First; save; undo",
    "copy; save; delete First; save; undo; save; redo; save; undo",
    "copy; save; delete First; save; undo; redo; undo",
    "copy; save; delete Copy; save; undo",
    "copy; save; delete First; delete Copy; save; undo; undo",
    "copy; save; delete First; save; delete Copy; save; undo; save; undo",
    "delete First; save; undo",
    "picture behind; copy; save; delete First; save; undo; save",
];

/// Shapes that were deleted or cut and come back, alone and with a copy of them on another page.
const SHAPES: [&str; 12] = [
    "delete 6; save; undo",
    "delete 6; undo",
    "copy; save; delete 6; save; undo",
    "copy; save; delete 6; undo",
    "copy; save; cut 6; save; undo",
    "copy; save; cut 6; undo",
    "copy; save; delete 9; save; undo",
    "copy; save; delete 9; undo",
    "delete 9; save; undo",
    "copy; save; cut 9; save; undo",
    "copy; save; delete 6,9,11,12,13; save; undo",
    "delete 6,9,11,12,13; save; undo",
];

/// What the shapes of a page lead to, by their `ID`s: the type of the row, and in words what is at its target.
type Leads = BTreeMap<u32, String>;

impl Desk {
    /// `file.save` or, with a name, `file.save_as`: the check after it names no object, no picture and no part.
    #[track_caller]
    fn keep(&mut self, name: Option<&str>) {
        let answer = match name {
            Some(name) => self.run("file.save_as", json!({ "path": self.dir.path(name) })),
            None => self.run("file.save", json!({})),
        };
        self.name = name.unwrap_or(&self.name).to_owned();
        let named = answer["checked"]["classes"].as_array().cloned().unwrap_or_default();
        let named: Vec<&str> = named.iter().filter_map(|class| class["class"].as_str()).collect();
        assert!(!["objects", "pictures", "kept-data"].iter().any(|class| named.contains(class)), "{answer}");
        assert!(!self.s.is_dirty(), "the drawing is clean after a save");
    }

    /// What the shapes of the pages lead to, by the name of the page: in the file, or for one of our own in the `.vsdx` that another session makes of it.
    fn leads(&self) -> BTreeMap<String, Leads> {
        if !self.name.ends_with(".vsdx") && !self.name.ends_with(".vsdm") {
            // (What the check says of this way is not asked: it is only how the file is looked into.)
            let mut other = Desk::opened(&self.name, &self.dir.read(&self.name));
            other.run("file.save_as", json!({ "path": other.dir.path("way.vsdx") }));
            other.name = "way.vsdx".to_owned();
            return other.leads();
        }
        let package = self.package();
        let (doc, _) = diacraft_vsdx::read(&self.dir.read(&self.name), &diacraft_vsdx::Limits::default()).unwrap();
        let mut found = BTreeMap::new();
        for page in doc.pages.iter() {
            let rels = package.rels(page.part_name.as_deref().unwrap()).unwrap();
            let lead = |id: Option<&str>| {
                let Some(row) = id.and_then(|id| rels.get(id)) else { return "nothing".to_owned() };
                let what = row.target.as_deref().map_or_else(|| row.target_raw.clone(), |target| named(package.part(target).unwrap()));
                format!("{} {what}", row.ty.rsplit('/').next().unwrap())
            };
            let shown = page.shapes.walk().filter_map(|(shape, _)| Some((shape.id, lead(shape.foreign.as_ref()?.rel_id.as_deref()))));
            found.insert(page.name.to_string(), shown.collect());
        }
        found
    }

    /// The `ID` of the page `name`.
    fn page_id(&self, name: &str) -> u32 {
        self.doc().pages.iter().find(|page| &*page.name == name).unwrap_or_else(|| panic!("no page {name}")).id
    }

    /// One step of a way. `delete`, `cut`, and `delete First` for a page.
    #[track_caller]
    fn step(&mut self, step: &str) {
        match step {
            "copy" => {
                let id = self.run("page.duplicate", json!({ "id": 1 }))["id"].clone();
                self.run("page.rename", json!({ "id": id, "name": "Copy" }));
            }
            "delete First" | "delete Copy" => {
                let id = self.page_id(step.trim_start_matches("delete "));
                self.run("page.delete", json!({ "id": id }));
            }
            "picture behind" => {
                let path = self.dir.write("new.png", &png(77));
                let id = self.run("insert.picture", json!({ "path": path, "page": 1 }))["id"].clone();
                self.run("shape.order", json!({ "ids": [id], "page": 1, "to": "back" }));
            }
            "undo" => self.undo(),
            "redo" => drop(self.run("edit.redo", json!({}))),
            "save" => self.keep(None),
            _ => {
                let (command, ids) = step.split_once(' ').unwrap();
                let ids: Vec<u32> = ids.split(',').map(|id| id.parse().unwrap()).collect();
                let command = if command == "cut" { "edit.cut" } else { "shape.delete" };
                self.run(command, json!({ "ids": ids, "page": 1 }));
            }
        }
    }
}

/// The file `name` of a page with two documents, of which the group 9 holds the first, a picture, a linked object and a linked picture, and of an empty page.
fn drawing_of_each_kind(name: &str) -> Desk {
    let shows = |id: u32, rel: &str| object(id, rel).replace(r#"ForeignType="Object" ObjectType="2""#, r#"ForeignType="EnhMetaFile""#);
    let group = format!(r#"<Shape ID="9" Type="Group"><Shapes>{}{}</Shapes></Shape>"#, object(5, "rId1"), rectangle(10));
    let shapes = [group, object(6, "rId2"), rectangle(7), shows(11, "rId3"), object(12, "rId4"), shows(13, "rId5")].concat();
    let page = PageSpec::new(1, "First")
        .sheet(&format!("{}{}", cell("PageWidth", "11"), cell("PageHeight", "8.5")))
        .shapes(&shapes)
        .rel("rId1", &package_type(), "../embeddings/document1.docx")
        .rel("rId2", &package_type(), "../embeddings/document2.docx")
        .rel("rId3", &format!("{OD}image"), "../media/loose.emf");
    let parts = documents()
        .part_without_override(&format!("{DIR}/media/loose.emf"), metafile(LOOSE_WIDE))
        .rel_external(PAGE1, "rId4", &format!("{OD}oleObject"), OBJECT_ADDRESS)
        .rel_external(PAGE1, "rId5", &format!("{OD}image"), PICTURE_ADDRESS);
    let mut file = VsdxBuilder::new().page(page).page(PageSpec::new(2, "Other").shapes(&rectangle(8))).with(parts);
    if name.ends_with(".vsdm") {
        file = file.document_type(VSDM);
    }
    let foreign = name.ends_with(".vsdx") || name.ends_with(".vsdm");
    let mut desk = Desk::opened(if foreign { name } else { "from.vsdx" }, &file.build());
    if !foreign {
        desk.keep(Some(name));
    }
    desk
}

/// What each shape leads to in the file that was opened.
fn all_of_them() -> Leads {
    let said = [
        (5, "package FIRST-SECRET".to_owned()),
        (6, "package SECOND-SECRET".to_owned()),
        (11, "image the loose picture".to_owned()),
        (12, format!("oleObject {OBJECT_ADDRESS}")),
        (13, format!("image {PICTURE_ADDRESS}")),
    ];
    said.into()
}

/// In words, which of the parts of these tests `bytes` are.
fn named(bytes: &[u8]) -> String {
    let parts = [
        (FIRST, document(FIRST)),
        (SECOND, document(SECOND)),
        ("the loose picture", metafile(LOOSE_WIDE)),
        ("the new picture", png(77)),
        ("the preview of FIRST", metafile(50)),
        ("the preview of SECOND", metafile(60)),
    ];
    parts.into_iter().find(|(_, part)| part == bytes).map_or_else(|| format!("{} bytes", bytes.len()), |(name, _)| name.to_owned())
}

/// Goes each of `ways` in a drawing of its own in the file type `ending`, and saves: each shape of the page and of its copy leads where it led in the file that was opened, and a save after that writes
/// the same bytes.
#[track_caller]
fn assert_each_way(ending: &str, ways: &[&str]) {
    for way in ways {
        let mut desk = drawing_of_each_kind(&format!("d.{ending}"));
        for step in way.split("; ") {
            desk.step(step);
        }
        desk.keep(None);
        let mut leads = desk.leads();
        leads.retain(|name, _| name != "Other");
        for (name, mut found) in leads {
            found.retain(|_, what| what != "image the new picture");
            assert_eq!(found, all_of_them(), "{way}: the page {name} of a .{ending}");
        }
        let bytes = desk.dir.read(&desk.name);
        desk.keep(None);
        assert!(desk.dir.read(&desk.name) == bytes, "{way}: a second save of a .{ending} writes the same bytes");
    }
}

#[test]
fn a_page_that_comes_back_has_its_documents_in_a_vsdx() {
    assert_each_way("vsdx", &PAGES);
}

#[test]
fn a_page_that_comes_back_has_its_documents_in_a_vsdm() {
    assert_each_way("vsdm", &PAGES);
}

#[test]
fn a_page_that_comes_back_has_its_documents_in_an_odg() {
    assert_each_way("odg", &PAGES);
}

#[test]
fn a_page_that_comes_back_has_its_documents_in_a_diacraft() {
    assert_each_way("diacraft", &PAGES);
}

#[test]
fn shapes_that_come_back_have_their_documents_in_a_vsdx() {
    assert_each_way("vsdx", &SHAPES);
}

#[test]
fn shapes_that_come_back_have_their_documents_in_a_vsdm() {
    assert_each_way("vsdm", &SHAPES);
}

#[test]
fn shapes_that_come_back_have_their_documents_in_an_odg() {
    assert_each_way("odg", &SHAPES);
}

#[test]
fn shapes_that_come_back_have_their_documents_in_a_diacraft() {
    assert_each_way("diacraft", &SHAPES);
}
