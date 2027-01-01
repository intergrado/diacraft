//! A document that a person deleted stays out of the file when another page is copied (`docs/commands/file.md`), whatever relationship `Id`s the shapes of that page have: each page of a
//! package counts its own, so the first picture of one page and the first document of another both are `rId1`. The files are looked through for the bytes of the documents. The other way round,
//! a copy of a page keeps its picture when the page that it was made from is deleted.

use diacraft_testkit::embedded_documents::metafile;

use super::*;

/// The width of the picture on the page that is copied.
const LOGO_WIDE: i32 = 77;

/// Ways that delete the page with the documents and copy the other.
const GONE: [&str; 6] = [
    "delete; copy",
    "delete; save; copy",
    "copy; delete",
    "delete; save; copy; save; copy",
    "save; open; delete; copy",
    "delete; copy; undo; undo; save; redo; redo",
];

/// Ways that end with the page that was copied, which holds the picture, deleted.
const ORIGINAL_GONE: [&str; 6] = [
    "copy; delete original",
    "copy; save; delete original",
    "copy; delete original; delete",
    "delete; copy; delete original",
    "delete document; copy; delete original",
    "copy; delete original; undo; redo",
];

/// Ways that bring the page that was copied back after it was deleted.
const ORIGINAL_BACK: [&str; 4] = [
    "copy; delete original; undo",
    "copy; delete original; save; undo",
    "copy; save; delete original; save; undo",
    "delete document; copy; delete original; save; undo",
];

/// Ways that bring the page back.
const BACK: [&str; 5] = [
    "delete; copy; undo; undo",
    "delete; save; copy; undo; undo",
    "delete; copy; save; undo; undo",
    "delete; save; copy; save; undo; undo",
    "copy; delete; save; undo",
];

/// Ways that copy the picture of page 2 with another command, with the page of the documents deleted. `add` makes page 4.
const OTHER_COMMANDS: [&str; 6] = [
    "delete; add; copy shape; paste",
    "delete; add; transfer a copy",
    "delete; add; transfer",
    "delete; duplicate shape",
    "delete; copy; duplicate its shape",
    "delete; copy; delete its source",
];

/// What the page that is copied holds beside a rectangle.
#[derive(Clone, Copy)]
enum Other {
    Nothing,
    /// A picture through the relationship `rId1`, which the first document has on its own page.
    Picture,
    /// The same on a background page.
    PictureBehind,
}

impl Desk {
    fn keep_as(&mut self, name: &str) {
        let path = self.dir.path(name);
        self.run("file.save_as", json!({ "path": path }));
        self.name = name.to_owned();
    }

    /// Goes the steps of `way`, and saves.
    fn go(&mut self, way: &str) {
        for step in way.split("; ").chain(["save"]) {
            match step {
                "delete" => drop(self.run("page.delete", json!({ "id": 1 }))),
                "delete original" => drop(self.run("page.delete", json!({ "id": 2 }))),
                "delete document" => drop(self.run("shape.delete", json!({ "ids": [5], "page": 1 }))),
                // (The copy is page 4, as an added page is.)
                "copy" => drop(self.run("page.duplicate", json!({ "id": 2 }))),
                "add" => drop(self.run("page.add", json!({}))),
                "copy shape" => drop(self.run("edit.copy", json!({ "page": 2, "ids": [9] }))),
                "paste" => drop(self.run("edit.paste", json!({ "page": 4 }))),
                "transfer" => drop(self.run("shape.transfer_page", json!({ "page": 2, "ids": [9], "to": 4 }))),
                "transfer a copy" => drop(self.run("shape.transfer_page", json!({ "page": 2, "ids": [9], "to": 4, "copy": true }))),
                "duplicate shape" => drop(self.run("shape.duplicate", json!({ "page": 2, "ids": [9] }))),
                "duplicate its shape" => drop(self.run("shape.duplicate", json!({ "page": 4, "ids": [9] }))),
                "delete its source" => drop(self.run("page.delete", json!({ "id": 2 }))),
                "undo" => self.undo(),
                "redo" => drop(self.run("edit.redo", json!({}))),
                "save" => drop(self.run("file.save", json!({}))),
                "open" => *self = Desk::opened(&self.name, &self.dir.read(&self.name)),
                _ => panic!("no step {step}"),
            }
        }
    }

    /// How many pages show the picture of page 2, in the drawing that another session reads from the file.
    fn logos(&self) -> usize {
        let mut other = Session::isolated();
        run(&mut other, "file.open", json!({ "path": self.dir.path(&self.name) }));
        other.document().unwrap().pages.iter().filter(|page| page.shapes.walk().any(|(shape, _)| shows_logo(shape))).count()
    }

    /// For each shape that shows the picture in the `.vsdx` that is the file, what the row of its page's part that it names leads to.
    fn led_to(&self) -> Vec<Vec<u8>> {
        let mut other = Session::isolated();
        run(&mut other, "file.open", json!({ "path": self.dir.path(&self.name) }));
        let package = self.package();
        let mut led = Vec::new();
        for page in other.document().unwrap().pages.iter() {
            for (shape, _) in page.shapes.walk().filter(|(shape, _)| shows_logo(shape)) {
                let rels = package.rels(page.part_name.as_deref().unwrap()).unwrap();
                let named = shape.foreign.as_ref().unwrap().rel_id.as_deref();
                let row =
                    rels.items.iter().find(|row| Some(row.id.as_str()) == named).unwrap_or_else(|| panic!("{} has no row {named:?}", page.name));
                led.push(package.part(row.target.as_deref().unwrap()).unwrap().to_vec());
            }
        }
        led
    }

    /// After the file was saved: its entries hold the picture, and in the `.vsdx` that it is, or that another session makes of it, `shown` shapes show the picture and lead to it.
    #[track_caller]
    fn assert_logo_led_to(mut self, shown: usize, said: &str) {
        assert!(!self.holding(metafile(LOGO_WIDE)).is_empty(), "{said}: the picture is not in {}", self.name);
        if !self.name.ends_with(".vsdx") {
            self = Desk::opened(&self.name, &self.dir.read(&self.name));
            self.keep_as("way.vsdx");
        }
        assert_eq!(self.led_to(), vec![metafile(LOGO_WIDE); shown], "{said}: what the shapes that show the picture lead to in {}", self.name);
    }
}

/// A shape 9 that shows the picture through the relationship `rel`.
fn logo(rel: &str) -> String {
    object(9, rel).replace(r#"ForeignType="Object" ObjectType="2""#, r#"ForeignType="EnhMetaFile""#)
}

/// The two documents, and the part of the picture.
fn documents_and_logo() -> diacraft_testkit::package::Pkg {
    documents().part_without_override(&format!("{DIR}/media/logo.emf"), metafile(LOGO_WIDE))
}

/// The file `name` of a page with the two documents, `rId1` and `rId2`, and of the page 2.
fn two_pages(name: &str, other: Other) -> Desk {
    two_pages_through(name, other, "rId1")
}

/// [`two_pages`] with the picture of page 2 through the relationship `rel`.
fn two_pages_through(name: &str, other: Other, rel: &str) -> Desk {
    let shapes = if matches!(other, Other::Nothing) { rectangle(8) } else { format!("{}{}", rectangle(8), logo(rel)) };
    let mut second = PageSpec::new(2, "Page-2").shapes(&shapes);
    let mut parts = documents();
    if !matches!(other, Other::Nothing) {
        second = second.rel(rel, &format!("{OD}image"), "../media/logo.emf");
        parts = documents_and_logo();
    }
    if matches!(other, Other::PictureBehind) {
        second = second.attrs(r#" Background="1""#);
    }
    let third = PageSpec::new(3, "Page-3").shapes(&rectangle(8));
    opened_as(name, &VsdxBuilder::new().page(page("")).page(second).page(third).with(parts).build())
}

/// The drawing of the `.vsdx` with the bytes `file`, as the file `name` of its type.
fn opened_as(name: &str, file: &[u8]) -> Desk {
    let mut desk = Desk::opened(if name.ends_with(".vsdx") { name } else { "from.vsdx" }, file);
    if desk.name != name {
        desk.keep_as(name);
    }
    desk
}

/// Whether a shape shows the picture.
fn shows_logo(shape: &Shape) -> bool {
    shape.foreign.as_ref().and_then(|data| data.picture.as_ref()).is_some_and(|shown| *shown.bytes == *metafile(LOGO_WIDE))
}

/// After each of `ways`, `pages` pages of a file of each of our types show the picture and lead to it, whether or not its `Id` is that of a deleted document.
#[track_caller]
fn assert_logo_each_way(ways: &[&str], pages: usize) {
    for ending in ["diacraft", "odg", "vsdx"] {
        for rel in ["rId1", "rId7"] {
            for way in ways {
                let said = format!("{way}, a .{ending}, the picture through {rel}");
                let mut desk = two_pages_through(&format!("d.{ending}"), Other::Picture, rel);
                desk.go(way);
                assert_eq!(desk.logos(), pages, "{said}: the pages that show the picture");
                desk.assert_logo_led_to(pages, &said);
            }
        }
    }
}

/// After each way that deletes the page, no entry of a file of the type `ending` holds a document, and each copy shows the picture.
#[track_caller]
fn assert_gone_each_way(ending: &str, other: Other) {
    for way in GONE {
        let mut desk = two_pages(&format!("d.{ending}"), other);
        desk.go(way);
        for text in [FIRST, SECOND] {
            assert_eq!(desk.holding(text), Vec::<String>::new(), "{way}: {text} is in a .{ending}");
        }
        let copies = way.split("; ").filter(|step| *step == "copy").count();
        let shown = if matches!(other, Other::Nothing) { 0 } else { copies + 1 };
        assert_eq!(desk.logos(), shown, "{way}: the pages of a .{ending} that show the picture");
    }
}

/// After each way that brings the page back, its shapes lead to their documents: in the file, or for one of our own in the `.vsdx` that another session makes of it.
#[track_caller]
fn assert_back_each_way(ending: &str, other: Other) {
    for way in BACK {
        let mut desk = two_pages(&format!("d.{ending}"), other);
        desk.go(way);
        if ending != "vsdx" {
            desk = Desk::opened(&desk.name, &desk.dir.read(&desk.name));
            desk.keep_as("way.vsdx");
        }
        assert_eq!(desk.shown_by(1, 5), document(FIRST), "{way}: a .{ending}");
        assert_eq!(desk.shown_by(1, 6), document(SECOND), "{way}: a .{ending}");
    }
}

#[test]
fn a_deleted_document_stays_out_of_a_diacraft_when_a_page_with_a_picture_of_its_id_is_copied() {
    assert_gone_each_way("diacraft", Other::Picture);
}

#[test]
fn a_deleted_document_stays_out_of_an_odg_when_a_page_with_a_picture_of_its_id_is_copied() {
    assert_gone_each_way("odg", Other::Picture);
}

#[test]
fn a_deleted_document_stays_out_of_a_vsdx_when_a_page_with_a_picture_of_its_id_is_copied() {
    assert_gone_each_way("vsdx", Other::Picture);
}

#[test]
fn a_deleted_document_stays_out_of_each_file_when_a_background_page_or_a_page_with_no_picture_is_copied() {
    for ending in ["diacraft", "odg", "vsdx"] {
        assert_gone_each_way(ending, Other::PictureBehind);
        assert_gone_each_way(ending, Other::Nothing);
    }
}

#[test]
fn a_deleted_document_stays_out_of_each_file_when_another_command_copies_a_picture_of_its_id() {
    for ending in ["diacraft", "odg", "vsdx"] {
        for way in OTHER_COMMANDS {
            let mut desk = two_pages(&format!("d.{ending}"), Other::Picture);
            desk.go(way);
            assert!(desk.logos() > 0, "{way}: a page of a .{ending} shows the picture");
            for text in [FIRST, SECOND] {
                assert_eq!(desk.holding(text), Vec::<String>::new(), "{way}: {text} is in a .{ending}");
            }
        }
    }
}

#[test]
fn the_documents_of_a_deleted_page_come_back_with_it_after_another_page_was_copied() {
    for ending in ["diacraft", "odg", "vsdx"] {
        assert_back_each_way(ending, Other::Picture);
        assert_back_each_way(ending, Other::Nothing);
    }
}

#[test]
fn a_copied_page_keeps_its_picture_when_the_page_it_was_copied_from_is_deleted() {
    assert_logo_each_way(&ORIGINAL_GONE, 1);
}

#[test]
fn the_page_that_was_copied_and_its_copy_both_show_the_picture_after_the_delete_is_undone() {
    assert_logo_each_way(&ORIGINAL_BACK, 2);
}
