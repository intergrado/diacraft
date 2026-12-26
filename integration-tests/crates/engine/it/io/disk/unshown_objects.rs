//! What no shape shows and a save cannot judge is named to the person and taken out by a command (`docs/commands/file.md`), through the commands: every
//! file is unpacked, and every entry of it, inflated, is looked through for the bytes of the thing and not for its name.

use diacraft_engine::Session;
use diacraft_opc::{Limits, Package};
use diacraft_testkit::embedded_documents::{
    FIRST, SECOND, document, document_part, documents, drawing, metafile, object, package_type, picture_part, rectangle,
};
use diacraft_testkit::package::{DIR, MasterSpec, OD, PageSpec, Pkg, VsdxBuilder, cell};
use diacraft_testkit::theme::ThemeXml;
use serde_json::{Value, json};

use crate::run;
use crate::support::native_common::Dir;
use crate::support::odg_build::{Drawing, part_names, rect};

const PAGE1: &str = "/visio/pages/page1.xml";

// ---- `.odg`: fill pictures, and pictures and objects that nothing names --------------------------------------------------------------

const LINKS: &str = r#"xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad""#;
const FILL_A: &[u8] = b"\x89PNG\r\n\x1a\nBRICKS-PICTURE";
const FILL_B: &[u8] = b"\x89PNG\r\n\x1a\nTILES-PICTURE";

/// A session with a file of its own on the disk.
struct Desk {
    dir: Dir,
    s: Session,
    name: String,
}

impl Desk {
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

    #[track_caller]
    fn save(&mut self) {
        self.run("file.save", json!({}));
        assert!(!self.s.is_dirty(), "the drawing is clean after a save");
    }

    fn bytes(&self) -> Vec<u8> {
        self.dir.read(&self.name)
    }

    /// The entries of the file, inflated, in the order of their names.
    fn entries(&self) -> Vec<(String, Vec<u8>)> {
        use diacraft_container::zip::Archive;
        let bytes = self.bytes();
        let mut archive = Archive::read(&bytes, &diacraft_container::Limits::default()).unwrap();
        let mut found = Vec::new();
        for at in 0..archive.entries().len() {
            let entry = archive.entries()[at].name.clone();
            let data = archive.inflate(at, &mut diacraft_container::Work::default()).unwrap_or_else(|e| panic!("{entry} is not read: {e}"));
            found.push((entry, data.to_vec()));
        }
        found.sort();
        found
    }

    /// The entries of the file, inflated, that hold `text`.
    fn holding(&self, text: &[u8]) -> Vec<String> {
        let entries = self.entries().into_iter();
        entries.filter(|(_, data)| data.windows(text.len()).any(|window| window == text)).map(|(entry, _)| entry).collect()
    }

    #[track_caller]
    fn assert_gone(&self, text: &str) {
        assert_eq!(self.holding(text.as_bytes()), Vec::<String>::new(), "{text} is in {}", self.name);
    }

    #[track_caller]
    fn assert_there(&self, text: &str) {
        assert_eq!(self.holding(text.as_bytes()).len(), 1, "{text} is in {:?} of {}", self.holding(text.as_bytes()), self.name);
    }

    /// The rows of the first page's part: the `Id` and the target.
    fn rows(&self) -> Vec<(String, String)> {
        let rels = Package::read(&self.bytes(), &Limits::default()).unwrap().rels(PAGE1).unwrap();
        let mut rows: Vec<(String, String)> = rels.items.iter().map(|row| (row.id.clone(), row.target_raw.clone())).collect();
        rows.sort();
        rows
    }

    /// The field `unshown_objects` of `document.inspect`, `Value::Null` when it is not there.
    fn unshown(&mut self) -> Value {
        self.run("document.inspect", json!({}))["unshown_objects"].clone()
    }

    fn notes(&mut self) -> Value {
        self.run("file.check_compatibility", json!({}))["notes"].clone()
    }

    fn remove(&mut self) -> Value {
        self.run("document.remove_unshown_objects", json!({}))
    }

    fn undo_steps(&mut self) -> Value {
        self.run("document.inspect", json!({}))["history"]["undo"].clone()
    }
}

/// The file D as DiaCraft 0.3.0 left it after shape 5 was deleted: all of D's parts and rows, and no shape 5.
fn left_behind(parts: Pkg) -> VsdxBuilder {
    let page = PageSpec::new(1, "Page-1")
        .sheet(&format!("{}{}", cell("PageWidth", "11"), cell("PageHeight", "8.5")))
        .shapes(&format!("{}{}", object(6, "rId2"), rectangle(7)))
        .rel("rId1", &package_type(), "../embeddings/document1.docx")
        .rel("rId2", &package_type(), "../embeddings/document2.docx");
    VsdxBuilder::new().page(page).with(parts)
}

#[test]
fn a_document_that_an_older_version_left_is_named_and_stays() {
    let mut desk = Desk::opened("d.vsdx", &left_behind(documents()).build());
    // The bytes of every part and of every row are the file's (R31 of the spec); how an archive packs them is no content of it. The one change is that a save says who wrote the file.
    let mut entries = desk.entries();
    let app = &mut entries.iter_mut().find(|(name, _)| name == "docProps/app.xml").unwrap().1;
    let said = String::from_utf8(std::mem::take(app)).unwrap();
    assert!(said.contains("<Application>Test Writer</Application>"), "{said}");
    *app = said.replace("<Application>Test Writer</Application>", "<Application>DiaCraft</Application>").into_bytes();
    desk.save();
    let saved = desk.entries();
    let other: Vec<&str> = entries.iter().zip(&saved).filter(|(was, is)| was != is).map(|(was, _)| was.0.as_str()).collect();
    assert!(other.is_empty() && saved.len() == entries.len(), "a save with no edit writes the same bytes, but not in {other:?}");
    let bytes = desk.bytes();
    desk.save();
    assert_eq!(desk.bytes(), bytes, "and the next one the same file");
    desk.run("shape.move", json!({ "ids": [7], "dx": 0.25, "dy": 0.0 }));
    desk.save();
    desk.assert_there(FIRST);
    assert_eq!(desk.rows().len(), 2);
    let said = desk.unshown();
    assert_eq!(said, json!({ "count": 1, "bytes": 3000, "items": [{ "part": document_part(1), "bytes": 3000 }] }));
    assert_eq!(desk.notes(), json!(["1 embedded document that no shape shows (3 KB). It is saved with the drawing."]));
}

#[test]
fn the_command_takes_what_no_shape_shows_and_one_undo_gives_it_back() {
    let file = left_behind(documents()).build();
    let was = Package::read(&file, &Limits::default()).unwrap();
    let mut desk = Desk::opened("d.vsdx", &file);
    assert_eq!(desk.remove(), json!({ "removed": 1, "bytes": 3000 }));
    assert_eq!(desk.undo_steps(), json!(1));
    assert_eq!(desk.unshown(), Value::Null);
    desk.save();
    desk.assert_gone(FIRST);
    desk.assert_there(SECOND);
    let names: Vec<String> = Package::read(&desk.bytes(), &Limits::default()).unwrap().parts().map(str::to_owned).collect();
    assert!(!names.iter().any(|name| name.contains("document1") || name.contains("image1")), "{names:?}");
    assert_eq!(desk.rows(), [("rId2".to_owned(), "../embeddings/document2.docx".to_owned())]);

    desk.run("edit.undo", json!({}));
    desk.save();
    desk.assert_there(FIRST);
    desk.assert_there(SECOND);
    assert_eq!(desk.rows().len(), 2);
    let package = Package::read(&desk.bytes(), &Limits::default()).unwrap();
    for part in [document_part(1), picture_part(1)] {
        assert_eq!(package.part(&part), was.part(&part), "{part}");
        assert_eq!(package.content_type(&part), was.content_type(&part), "{part}");
    }

    desk.run("edit.redo", json!({}));
    desk.save();
    desk.assert_gone(FIRST);
    assert_eq!(desk.rows().len(), 1);
}

#[test]
fn a_drawing_with_nothing_unshown_says_nothing_and_the_command_records_no_step() {
    let mut desk = Desk::opened("d.vsdx", &drawing().build());
    assert_eq!(desk.unshown(), Value::Null);
    assert_eq!(desk.notes(), Value::Null);
    assert_eq!(desk.remove(), json!({ "removed": 0, "bytes": 0 }));
    assert_eq!(desk.undo_steps(), json!(0));
    assert!(!desk.s.is_dirty());
}

#[test]
fn what_a_person_deleted_in_this_session_is_not_counted_and_a_shared_document_is_shown() {
    let mut desk = Desk::opened("d.vsdx", &drawing().build());
    desk.run("shape.delete", json!({ "ids": [5] }));
    assert_eq!(desk.unshown(), Value::Null, "the next save lets the document go by itself");
    assert_eq!(desk.remove()["removed"], json!(0));

    // A left-over row on one page to a document that a shape of another page shows.
    let one = PageSpec::new(1, "A").shapes(&rectangle(7)).rel("rId1", &package_type(), "../embeddings/document1.docx");
    let two = PageSpec::new(2, "B").shapes(&object(6, "rId4")).rel("rId4", &package_type(), "../embeddings/document1.docx");
    let mut desk = Desk::opened("d.vsdx", &VsdxBuilder::new().page(one).page(two).with(documents()).build());
    assert_eq!(desk.unshown(), Value::Null, "the shape on the other page shows it");
    assert_eq!(desk.remove(), json!({ "removed": 0, "bytes": 0 }));
}

#[test]
fn a_linked_address_that_no_shape_shows_goes_with_the_command() {
    let target = "file:///C:/Users/ann/plan.docx";
    let file = left_behind(documents().rel_external(PAGE1, "rId9", &format!("{OD}oleObject"), target)).build();
    let mut desk = Desk::opened("d.vsdx", &file);
    let said = desk.unshown();
    assert_eq!(said["count"], json!(2), "{said}");
    assert_eq!(desk.remove(), json!({ "removed": 2, "bytes": 3000 }));
    desk.save();
    desk.assert_gone("Users/ann");
    desk.run("edit.undo", json!({}));
    desk.save();
    desk.assert_there("Users/ann");
}

#[test]
fn a_macro_project_that_no_shape_shows_is_never_counted_or_taken() {
    let project = format!("{DIR}/vbaProject.bin");
    let ms = "http://schemas.microsoft.com/office/2006/relationships/"; // brand-ok: a relationship type the format defines
    let macro_enabled = "application/vnd.ms-visio.drawing.macroEnabled.main+xml"; // brand-ok: a content type the format defines
    let parts = documents()
        .part(&project, "application/vnd.ms-office.vbaProject", document("PROJECT-BYTES"))
        .rel("/visio/document.xml", "rId70", &format!("{ms}vbaProject"), "vbaProject.bin")
        .rel(PAGE1, "rId3", &format!("{OD}oleObject"), "../vbaProject.bin");
    let page = PageSpec::new(1, "Page-1").shapes(&rectangle(7));
    let mut desk = Desk::opened("d.vsdm", &VsdxBuilder::new().document_type(macro_enabled).page(page).with(parts).build());
    assert_eq!(desk.unshown(), Value::Null);
    assert_eq!(desk.remove()["removed"], json!(0));
    desk.run("shape.move", json!({ "ids": [7], "dx": 0.25, "dy": 0.0 }));
    desk.save();
    desk.assert_there("PROJECT-BYTES");
}

// ---- a page or a master that is gone ------------------------------------------------------------------------------------------------

/// `file.save_as` in the type `ending`, and that file opened by another session.
fn by_way_of(mut desk: Desk, ending: &str) -> Desk {
    let name = format!("way.{ending}");
    let path = desk.dir.path(&name);
    desk.run("file.save_as", json!({ "path": path }));
    Desk::opened(&name, &desk.dir.read(&name))
}

/// The file `bytes` with `is` for `was` in its entry `name`, which holds `was` once.
fn rewritten(bytes: &[u8], name: &str, was: &str, is: &str) -> Vec<u8> {
    use diacraft_container::zip::{Archive, ArchiveWriter, Method};
    let mut archive = Archive::read(bytes, &diacraft_container::Limits::default()).unwrap();
    let mut out = ArchiveWriter::new();
    for at in 0..archive.entries().len() {
        let entry = archive.entries()[at].name.clone();
        let mut data = archive.inflate(at, &mut diacraft_container::Work::default()).unwrap();
        if entry == name {
            let text = String::from_utf8(data).unwrap();
            assert_eq!(text.matches(was).count(), 1, "{was} in {text}");
            data = text.replace(was, is).into_bytes();
        }
        out.add(&entry, &data, Method::Stored).unwrap();
    }
    out.finish().unwrap()
}

/// A file of the type `ending` that holds the row to the first document as a row of the part `source`, which no page and no master has: what is left of one that was deleted. Its page shows the
/// second document, and it has a master.
fn left_by(source: &str, ending: &str) -> Desk {
    let page = PageSpec::new(1, "Page-1")
        .shapes(&format!("{}{}", object(6, "rId2"), rectangle(7)))
        .rel("rId2", &package_type(), "../embeddings/document2.docx")
        .rel("rId9", &package_type(), "../embeddings/document1.docx");
    let file = VsdxBuilder::new().master(MasterSpec::new(4, "Plain").shapes(&rectangle(5))).page(page).with(documents()).build();
    let desk = by_way_of(Desk::opened("d.vsdx", &file), ending);
    let entry = if ending == "odg" { "DiaCraft/document.xml" } else { "document.xml" };
    let row = |of: &str| format!(r#"<diacraft:rel source="{of}" id="rId9""#);
    Desk::opened(&desk.name, &rewritten(&desk.bytes(), entry, &row(PAGE1), &row(source)))
}

#[test]
fn a_document_of_a_page_or_a_master_that_is_gone_is_named_taken_out_and_back_after_undo() {
    let left = json!({ "count": 1, "bytes": 3000, "items": [{ "part": document_part(1), "bytes": 3000 }] });
    for ending in ["diacraft", "odg"] {
        for source in ["/visio/pages/page9.xml", "/visio/masters/master9.xml"] {
            let mut desk = left_by(source, ending);
            assert_eq!(desk.unshown(), left, "{source} in a .{ending}");
            assert_eq!(
                desk.notes(),
                json!(["1 embedded document that no shape shows (3 KB). It is saved with the drawing."]),
                "{source} in a .{ending}"
            );
            // No save drops it by itself.
            desk.run("shape.move", json!({ "ids": [7], "dx": 0.25, "dy": 0.0 }));
            desk.save();
            desk.assert_there(FIRST);

            assert_eq!(desk.remove(), json!({ "removed": 1, "bytes": 3000 }), "{source} in a .{ending}");
            assert_eq!(desk.undo_steps(), json!(2), "the move, and one step for the removal");
            assert_eq!(desk.unshown(), Value::Null);
            desk.save();
            desk.assert_gone(FIRST);
            desk.assert_there(SECOND);

            desk.run("edit.undo", json!({}));
            assert_eq!(desk.unshown(), left);
            desk.save();
            desk.assert_there(FIRST);
            assert_eq!(Desk::opened(&desk.name, &desk.bytes()).unshown(), left, "and another session reads it from the .{ending}");
            desk.run("edit.redo", json!({}));
            desk.save();
            desk.assert_gone(FIRST);
        }
    }
}

#[test]
fn a_row_of_another_program_on_a_page_that_is_there_is_not_named() {
    // Settings of another program that hold a picture, and a picture that shapes show and that leads to one of its own: neither is a page, and no page of the drawing is gone.
    let settings = format!("{DIR}/other/settings.bin");
    let shown = format!("{DIR}/media/shown.emf");
    let picture = object(8, "rId7").replace(r#"ForeignType="Object" ObjectType="2""#, r#"ForeignType="EnhMetaFile""#);
    let page = PageSpec::new(1, "Page-1").shapes(&format!("{picture}{}", rectangle(7))).rel("rId7", &format!("{OD}image"), "../media/shown.emf").rel(
        "rId8",
        "urn:example:settings",
        "../other/settings.bin",
    );
    let parts = documents()
        .part(&settings, "application/octet-stream", document("SETTINGS-BYTES"))
        .rel(&settings, "rId1", &format!("{OD}image"), "../media/image1.emf")
        .part_without_override(&shown, metafile(70))
        .rel(&shown, "rId1", &format!("{OD}image"), "image2.emf");
    let file = VsdxBuilder::new().theme(ThemeXml::default().xml().as_bytes()).page(page).with(parts).build();
    for ending in ["vsdx", "diacraft", "odg"] {
        let mut desk = by_way_of(Desk::opened("d.vsdx", &file), ending);
        assert_eq!(desk.unshown(), Value::Null, "a .{ending}");
        assert_eq!(desk.remove(), json!({ "removed": 0, "bytes": 0 }), "a .{ending}");
        desk.assert_there("SETTINGS-BYTES");
    }
}

#[test]
fn nothing_is_named_in_a_drawing_that_lost_no_page_and_in_one_that_a_page_was_just_deleted_from() {
    let master = MasterSpec::new(4, "Letterhead").shapes(&object(5, "rId3")).rel("rId3", &package_type(), "../embeddings/document1.docx");
    let more = PageSpec::new(2, "Page-2").shapes(&rectangle(8));
    let file = drawing().master(master).page(more).build();
    for ending in ["vsdx", "diacraft", "odg"] {
        let mut start = Desk::opened("d.vsdx", &file);
        start.run("page.duplicate", json!({ "id": 1 }));
        let mut desk = by_way_of(start, ending);
        assert_eq!(desk.unshown(), Value::Null, "a .{ending} with a page, its copy and a master");
        desk.run("page.delete", json!({ "id": 1 }));
        assert_eq!(desk.unshown(), Value::Null, "the next save lets go of what only the page showed");
        desk.save();
        assert_eq!(Desk::opened(&desk.name, &desk.bytes()).unshown(), Value::Null, "a .{ending} after the save");
        desk.assert_there(SECOND);
    }
}

/// A drawing of one rectangle filled with `Bricks` and one plain rectangle; a named style that no shape uses fills with `Tiles`.
fn fills() -> Vec<u8> {
    let definitions = format!(
        r#"<draw:fill-image draw:name="Bricks" xlink:href="Pictures/bricks.png" {LINKS}/><draw:fill-image draw:name="Tiles" xlink:href="Pictures/tiles.png" {LINKS}/><style:style style:name="Tiled" style:family="graphic"><style:graphic-properties draw:fill="bitmap" draw:fill-image-name="Tiles"/></style:style>"#
    );
    let bricks = r#"<style:style style:name="gr3" style:family="graphic"><style:graphic-properties draw:fill="bitmap" draw:fill-image-name="Bricks"/></style:style>"#;
    let mut drawing = Drawing::new().common(&definitions).page(&format!(
        "{}{}",
        rect("A", (2.0, 3.0, 4.0, 2.0), "").replacen("draw:style-name=\"gr1\"", "draw:style-name=\"gr3\"", 1),
        rect("B", (8.0, 3.0, 4.0, 2.0), "")
    ));
    drawing.auto.push_str(bricks);
    drawing.file("Pictures/bricks.png", FILL_A).file("Pictures/tiles.png", FILL_B).bytes()
}

fn id_of_shape(desk: &Desk, name: &str) -> u32 {
    crate::support::odg_build::id_of(desk.s.document().unwrap(), 0, name)
}

#[test]
fn a_fill_picture_whose_last_shape_was_deleted_is_named_taken_out_and_back_after_undo() {
    let mut desk = Desk::opened("f.odg", &fills());
    let said = desk.unshown();
    assert_eq!(said["count"], json!(0), "a fill that a shape uses is shown: {said}");
    assert_eq!(said["kept_by_styles"][0]["fill"], json!("Tiles"));
    let a = id_of_shape(&desk, "A");
    desk.run("shape.delete", json!({ "ids": [a] }));
    let said = desk.unshown();
    assert_eq!((&said["count"], &said["items"][0]["part"]), (&json!(1), &json!("Bricks")), "{said}");
    desk.save();
    assert_eq!(desk.remove()["removed"], json!(1));
    desk.save();
    desk.assert_gone("BRICKS-PICTURE");
    desk.assert_there("TILES-PICTURE");
    assert!(desk.holding(b"draw:name=\"Bricks\"").is_empty(), "the definition is gone too");
    assert!(!part_names(&desk.bytes()).iter().any(|name| name == "Pictures/bricks.png"));

    desk.run("edit.undo", json!({}));
    assert_eq!(desk.unshown()["count"], json!(1));
    desk.save();
    desk.assert_there("BRICKS-PICTURE");
    assert!(!desk.holding(b"draw:name=\"Bricks\"").is_empty(), "the definition is back");
}

#[test]
fn a_fill_that_a_named_style_uses_stays_unless_the_person_asks() {
    let mut desk = Desk::opened("f.odg", &fills());
    assert_eq!(desk.remove()["removed"], json!(0));
    assert_eq!(desk.notes(), json!(["1 fill picture that only a named style uses (1 KB). It is saved with the drawing."]));
    assert_eq!(desk.run("document.remove_unshown_objects", json!({ "fills_in_styles": true }))["removed"], json!(1));
    desk.save();
    desk.assert_gone("TILES-PICTURE");
    desk.assert_there("BRICKS-PICTURE");
}

/// A drawing with a picture frame, and a picture and an object's folder that no frame names, as a version that left them behind would have it.
fn leftovers() -> Vec<u8> {
    let frame = format!(
        "<draw:frame draw:style-name=\"gr1\" draw:layer=\"layout\" draw:name=\"P\" svg:width=\"3cm\" svg:height=\"2cm\" svg:x=\"2cm\" svg:y=\"15cm\"><draw:image xlink:href=\"Pictures/shown.png\" {LINKS}/></draw:frame>"
    );
    let png = |text: &str| [b"\x89PNG\r\n\x1a\n".as_slice(), text.as_bytes()].concat();
    Drawing::new()
        .page(&frame)
        .file("Pictures/shown.png", &png("SHOWN-PICTURE"))
        .file("Pictures/loose.png", &png("LOOSE-PICTURE"))
        .file("Object 9/content.xml", b"OBJECT-NINE")
        .bytes()
}

#[test]
fn entries_that_nothing_names_are_named_taken_out_and_back_after_undo() {
    let mut desk = Desk::opened("l.odg", &leftovers());
    let said = desk.unshown();
    assert_eq!(said["count"], json!(2), "{said}");
    assert_eq!(desk.remove()["removed"], json!(2));
    desk.save();
    desk.assert_gone("LOOSE-PICTURE");
    desk.assert_gone("OBJECT-NINE");
    desk.assert_there("SHOWN-PICTURE");
    let names = part_names(&desk.bytes());
    assert!(!names.iter().any(|name| name.starts_with("Object 9") || name == "Pictures/loose.png"), "{names:?}");
    assert!(desk.holding(b"Object 9").is_empty(), "no manifest row is left for it");

    desk.run("edit.undo", json!({}));
    desk.save();
    desk.assert_there("LOOSE-PICTURE");
    desk.assert_there("OBJECT-NINE");
    desk.run("edit.redo", json!({}));
    desk.save();
    desk.assert_gone("LOOSE-PICTURE");
}
