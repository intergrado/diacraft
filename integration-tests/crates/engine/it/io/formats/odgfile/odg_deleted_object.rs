//! What a person deletes of a drawing that was opened from an `.odg` is in no file they save after it, and an undo puts it into the next one,
//! through the commands. Every entry of a file, inflated, is looked through for the bytes, and not for a name.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use diacraft_engine::Session;
use serde_json::json;

use crate::io::across::across::{compound, object_frame, png};
use crate::io::formats::odgfile::odg_file::{assert_reopens_as_saved, assert_saves_again_as_no_edit, refused, save, save_loose, shift};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, id_of, open_bytes_in, part_bytes, part_names, rect};

const CONTENT: &str = "<office:document-content>OBJECT-CONTENT-BYTES</office:document-content>";
const STYLES: &str = "<office:document-styles>OBJECT-STYLES-BYTES</office:document-styles>";
const NOBODY: &str = "NOBODY-NAMED-THIS";

/// The picture that stands for the object, the picture of the frame `P`, and a picture that nobody names.
const REPLACEMENT: u8 = 77;
const PICTURE: u8 = 120;
const LOOSE: u8 = 200;

/// The types a drawing of an `.odg` is saved as beside its own.
const OTHER_TYPES: [&str; 2] = ["b.diacraft", "b.vsdx"];

/// A deletion of an object: its name, the drawing, and what takes the shape or the page away that shows it.
type Case = (&'static str, Drawing, fn(&mut Session));

/// The frame `name` at `top` cm, which holds `inside`.
fn frame(name: &str, top: u32, inside: &str) -> String {
    format!(
        "<draw:frame draw:style-name=\"gr1\" draw:layer=\"layout\" draw:name=\"{name}\" svg:width=\"4cm\" svg:height=\"2cm\" svg:x=\"2cm\" svg:y=\"{top}cm\">{inside}</draw:frame>"
    )
}

fn image(href: &str) -> String {
    format!("<draw:image xlink:href=\"{href}\" xlink:type=\"simple\" xlink:show=\"embed\" xlink:actuate=\"onLoad\"/>")
}

/// The object and the image that stands for it.
fn object() -> String {
    let link = "xlink:href=\"./Object 1\" xlink:type=\"simple\" xlink:show=\"embed\" xlink:actuate=\"onLoad\"";
    format!("<draw:object {link}/>{}", image("./ObjectReplacements/Object 1"))
}

/// The rectangle `A` and `shapes`, in a package with the entries of the object, a picture for `P`, and two entries that nobody names.
fn drawing(shapes: &[String]) -> Drawing {
    Drawing::new()
        .page(&[rect("A", (12.0, 3.0, 4.0, 2.0), "hello"), shapes.concat()].concat())
        .file("Object 1/content.xml", CONTENT.as_bytes())
        .file("Object 1/styles.xml", STYLES.as_bytes())
        .file("ObjectReplacements/Object 1", &png(REPLACEMENT))
        .file("Pictures/p.png", &png(PICTURE))
        .file("Object 9/content.xml", NOBODY.as_bytes())
        .file("Pictures/loose.png", &png(LOOSE))
}

/// The object in the frame `O`, and the picture in the frame `P`.
fn both() -> Drawing {
    drawing(&[frame("O", 9, &object()), frame("P", 15, &image("Pictures/p.png"))])
}

/// The entries of the package `bytes`, inflated, that hold `needle`: those of a file of any of our types.
fn holding(bytes: &[u8], needle: &[u8]) -> Vec<String> {
    let mut archive = diacraft_container::zip::Archive::read(bytes, &diacraft_container::Limits::default()).unwrap();
    let mut found = Vec::new();
    for at in 0..archive.entries().len() {
        let entry = archive.entries()[at].name.clone();
        let Ok(data) = archive.inflate(at, &mut diacraft_container::Work::default()) else { continue };
        if data.windows(needle.len()).any(|window| window == needle) {
            found.push(entry);
        }
    }
    found
}

/// Whether the file holds the object: every byte of its folder and of the picture that stands for it, or none.
#[track_caller]
fn assert_object(bytes: &[u8], there: bool, what: &str) {
    let replacement = png(REPLACEMENT);
    for needle in [&b"OBJECT-CONTENT-BYTES"[..], &b"OBJECT-STYLES-BYTES"[..], &replacement[..]] {
        let found = holding(bytes, needle);
        assert_eq!(!found.is_empty(), there, "{what}: {} is in {found:?}", String::from_utf8_lossy(needle).escape_debug());
    }
}

#[track_caller]
fn assert_picture(bytes: &[u8], there: bool, what: &str) {
    let found = holding(bytes, &png(PICTURE));
    assert_eq!(!found.is_empty(), there, "{what}: the picture is in {found:?}");
}

fn delete(s: &mut Session, name: &str) {
    let id = id_of(s.document().unwrap(), 0, name);
    run(s, "shape.delete", json!({ "ids": [id] }));
}

fn undo(s: &mut Session) {
    run(s, "edit.undo", json!({}));
}

/// `file.save_as` to `name` → the file.
fn save_as(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    run(s, "file.save_as", json!({ "path": dir.path(name) }));
    dir.read(name)
}

/// The picture that the shape `name` of the file `file` shows, opened in a session of its own.
fn shown(dir: &Dir, file: &str, name: &str) -> Option<Vec<u8>> {
    let mut other = Session::isolated();
    run(&mut other, "file.open", json!({ "path": dir.path(file) }));
    let doc = other.document().unwrap();
    let shape = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.name_u.as_deref() == Some(name))?;
    Some(shape.foreign.as_ref()?.picture.as_ref()?.bytes.to_vec())
}

// ---- the drawing's own file -----------------------------------------------------------------------------------------------------------

/// A picture and an object that were deleted leave the file with the save, come back into it with an undo and a save, and leave it again with a redo.
#[test]
fn a_deleted_picture_and_a_deleted_object_leave_the_file_and_an_undo_puts_them_back() {
    for (name, wanted) in [("P", png(PICTURE)), ("O", png(REPLACEMENT))] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &both().bytes());
        let assert_there = |there: bool, what: &str| {
            let bytes = dir.read("a.odg");
            assert_picture(&bytes, there || name != "P", what);
            assert_object(&bytes, there || name != "O", what);
        };
        assert_there(true, "opened");
        delete(&mut s, name);
        assert_eq!(save(&mut s)["edited"], true);
        assert_there(false, "deleted and saved");
        undo(&mut s);
        assert_eq!(save(&mut s)["edited"], true);
        assert_there(true, "undone and saved");
        assert_eq!(shown(&dir, "a.odg", name), Some(wanted), "{name} shows its picture");
        assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
        run(&mut s, "edit.redo", json!({}));
        save(&mut s);
        assert_there(false, "deleted by a redo and saved");
    }
}

/// An object that names an entry the package never had: nothing of it is written, and the file on the disk is as it was.
#[test]
fn an_object_with_a_missing_entry_is_refused_after_an_undo_and_the_file_is_not_touched() {
    let dir = Dir::new();
    let missing = "<draw:object xlink:href=\"./Object 7\" xlink:type=\"simple\"/>";
    let shapes = [frame("O", 9, missing), frame("Q", 12, &format!("{missing}{}", image("./ObjectReplacements/Object 1")))];
    let mut s = open_bytes_in(&dir, "a.odg", &drawing(&shapes).bytes());
    for name in ["O", "Q"] {
        delete(&mut s, name);
        save(&mut s);
        let before = dir.read("a.odg");
        undo(&mut s);
        let said = refused(&mut s);
        assert!(said.contains("an object") && said.contains("not copied") && !said.contains("Object 7"), "{name}: {said}");
        assert_eq!(dir.read("a.odg"), before, "{name}: nothing was written");
        run(&mut s, "edit.redo", json!({}));
        save_loose(&mut s);
    }
}

/// A copy of an object that came back is a copy still: the one that came back has its old names, and the copy the next number.
#[test]
fn a_copy_beside_an_object_that_came_back_has_entries_of_its_own() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &both().bytes());
    delete(&mut s, "O");
    save(&mut s);
    undo(&mut s);
    let id = id_of(s.document().unwrap(), 0, "O");
    run(&mut s, "shape.duplicate", json!({ "ids": [id] }));
    save(&mut s);
    let bytes = dir.read("a.odg");
    for name in ["Object 1/content.xml", "Object 10/content.xml"] {
        assert_eq!(part_bytes(&bytes, name).as_deref(), Some(CONTENT.as_bytes()), "{name} (`Object 9` is the file's own)");
    }
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    undo(&mut s);
    save(&mut s);
    let bytes = dir.read("a.odg");
    assert_object(&bytes, true, "the copy undone");
    assert!(!part_names(&bytes).iter().any(|name| name.contains("Object 10")), "{:?}", part_names(&bytes));
}

/// A flat drawing holds an object and a picture in the element of the frame, so they leave it and come back with that.
#[test]
fn an_object_of_a_flat_drawing_leaves_the_file_and_comes_back_in_its_frame() {
    let picture = STANDARD.encode(png(REPLACEMENT));
    let inside = format!(
        "<draw:object><office:document office:mimetype=\"application/vnd.oasis.opendocument.chart\" office:version=\"1.3\">\
         <office:body><office:chart>INLINE-OBJECT</office:chart></office:body></office:document></draw:object>\
         <draw:image><office:binary-data>{picture}</office:binary-data></draw:image>"
    );
    let flat = Drawing::new().page(&[rect("A", (12.0, 3.0, 4.0, 2.0), ""), frame("O", 9, &inside)].concat());
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.fodg", &flat.flat_bytes());
    let there = || String::from_utf8(dir.read("a.fodg")).unwrap().contains("INLINE-OBJECT");
    delete(&mut s, "O");
    save_loose(&mut s);
    assert!(!there(), "deleted");
    assert_eq!(shown(&dir, "a.fodg", "O"), None);
    undo(&mut s);
    save_loose(&mut s);
    assert!(there(), "undone");
    assert_eq!(shown(&dir, "a.fodg", "O"), Some(png(REPLACEMENT)));
}

// ---- a file of another type -----------------------------------------------------------------------------------------------------------

/// V75 and the first half of V17: a file of another type made from the drawing holds nothing of what was deleted, whether the `.odg` was saved in between or not, and the `.odg` is as it was.
#[test]
fn a_file_of_another_type_holds_nothing_of_a_deleted_object_and_the_odg_stays_as_it_was() {
    for name in OTHER_TYPES {
        for saved_before in [false, true] {
            let what = format!("{name}, saved before: {saved_before}");
            let dir = Dir::new();
            let mut s = open_bytes_in(&dir, "a.odg", &both().bytes());
            delete(&mut s, "O");
            if saved_before {
                save(&mut s);
            }
            let odg = dir.read("a.odg");
            let made = save_as(&mut s, &dir, name);
            assert_object(&made, false, &what);
            assert_picture(&made, true, &what);
            for of_the_object in ["Object 1/", "ObjectReplacements/Object 1"] {
                assert_eq!(holding(&made, of_the_object.as_bytes()), Vec::<String>::new(), "{what}: {of_the_object} is named");
            }
            assert_eq!(dir.read("a.odg"), odg, "{what}: the .odg is as it was");

            delete(&mut s, "P");
            let made = save_as(&mut s, &dir, &format!("second-{name}"));
            assert_object(&made, false, &what);
            assert_picture(&made, false, &what);
        }
    }
}

/// The object alone, shown by two frames that both go, in a group, on a page and on a background page that are deleted.
fn deletions() -> Vec<Case> {
    let two = frame("O2", 15, &object());
    let group = format!("<draw:g draw:name=\"G\">{}{}</draw:g>", rect("R", (12.0, 9.0, 4.0, 2.0), ""), frame("O", 9, &object()));
    let second = || both().page(&frame("Q", 9, "<draw:text-box/>"));
    vec![
        ("alone", both(), |s| delete(s, "O")),
        ("two frames", drawing(&[frame("O", 9, &object()), two]), |s| {
            delete(s, "O");
            delete(s, "O2");
        }),
        ("in a group", drawing(&[group]), |s| delete(s, "G")),
        ("on a page", second(), |s| delete_page(s, None)),
        ("on a background page", second(), |s| delete_page(s, Some("background"))),
    ]
}

/// Deletes the first page, once it is of the type `kind`.
fn delete_page(s: &mut Session, kind: Option<&str>) {
    let id = s.document().unwrap().pages.get(0).unwrap().id;
    if let Some(kind) = kind {
        run(s, "page.type", json!({ "page": id, "type": kind }));
    }
    run(s, "page.delete", json!({ "id": id }));
}

/// The whole walk: a deleted object is in no file that is saved after it, of any type and in any order, in the session and from the `.diacraft` file opened again; an undo gives it to the next save.
#[test]
fn a_deleted_object_is_in_no_file_of_a_walk_through_the_types_and_an_undo_brings_it_back() {
    for (what, drawing, delete) in deletions() {
        let gone = |bytes: &[u8], file: &str| {
            assert_object(bytes, false, &format!("{what}, {file}"));
            for name in ["Object 1", "ObjectReplacements/Object 1"] {
                assert_eq!(holding(bytes, name.as_bytes()), Vec::<String>::new(), "{what}, {file}: {name} is named");
            }
        };
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &drawing.bytes());
        delete(&mut s);
        gone(&save_as(&mut s, &dir, "b.diacraft"), "b.diacraft");
        gone(&save_as(&mut s, &dir, "c.odg"), "c.odg");

        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": dir.path("b.diacraft") }));
        gone(&save_as(&mut again, &dir, "d.vsdx"), "d.vsdx");
        gone(&save_as(&mut again, &dir, "e.odg"), "e.odg");

        // (The page and its type are two steps.)
        while !holds_the_object(&s) {
            undo(&mut s);
        }
        // (A page that an undo brings back is not written into a file that has lost it.)
        if what.starts_with("on a") {
            assert_object(&save_as(&mut s, &dir, "f.diacraft"), true, &format!("{what}: undone and saved as another type"));
            continue;
        }
        save_loose(&mut s);
        assert_object(&dir.read("c.odg"), true, &format!("{what}: undone and saved"));
        let saved = dir.read("c.odg");
        assert_eq!(save_loose(&mut s)["edited"], false, "{what}: a second save is no edit");
        assert_eq!(dir.read("c.odg"), saved, "{what}");
        assert_object(&save_as(&mut s, &dir, "f.diacraft"), true, &format!("{what}: undone and saved as another type"));
    }
}

/// Whether a shape of the drawing shows the object.
fn holds_the_object(s: &Session) -> bool {
    let shapes = s.document().unwrap().pages.iter().flat_map(|page| page.shapes.walk());
    shapes.filter_map(|(shape, _)| shape.foreign.as_ref()?.picture.as_ref()).any(|picture| *picture.bytes == *png(REPLACEMENT))
}

/// Two frames show the object and one of them is deleted: the other keeps it in every file.
#[test]
fn an_object_that_another_frame_shows_stays_in_every_file_of_a_walk() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &drawing(&[frame("O", 9, &object()), frame("O2", 15, &object())]).bytes());
    delete(&mut s, "O");
    for name in ["b.diacraft", "c.odg", "d.vsdx"] {
        assert_object(&save_as(&mut s, &dir, name), true, name);
    }
}

/// The control: with nothing deleted, the same files hold it all.
#[test]
fn a_file_of_another_type_holds_the_object_that_is_on_the_page() {
    for name in OTHER_TYPES {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &both().bytes());
        let made = save_as(&mut s, &dir, name);
        assert_object(&made, true, name);
        assert_picture(&made, true, name);
    }
}

/// An object that an undo brought back since the `.odg` was saved without it: the drawing alone holds its entries, and the file of another type is written with them.
#[test]
fn a_file_of_another_type_holds_the_object_that_an_undo_brought_back() {
    for name in OTHER_TYPES {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &both().bytes());
        delete(&mut s, "O");
        save(&mut s);
        undo(&mut s);
        assert_object(&save_as(&mut s, &dir, name), true, name);

        // The same when the undo comes after the save as another type.
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &both().bytes());
        delete(&mut s, "O");
        assert_object(&save_as(&mut s, &dir, name), false, name);
        undo(&mut s);
        save_loose(&mut s);
        assert_object(&dir.read(name), true, &format!("{name}, undone and saved"));
    }
}

/// An object that a VSDX file holds as an embedding, brought back by an undo after the Save As: each save after that keeps it in the file, once, whatever else is edited, and so does a deletion
/// that is saved and undone again.
#[test]
fn an_embedding_that_an_undo_brought_back_stays_in_the_file_save_after_save() {
    let odg = Drawing::new()
        .page(&[rect("R", (12.0, 3.0, 4.0, 2.0), "hello"), object_frame()].concat())
        .file("Object 1", &compound())
        .file("ObjectReplacements/Object 1", &png(REPLACEMENT));
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &odg.bytes());
    let held = |times: usize, what: &str| {
        let found = holding(&dir.read("b.vsdx"), &compound());
        assert_eq!(found.len(), times, "{what}: the object is in {found:?}");
    };
    delete(&mut s, "A");
    save_as(&mut s, &dir, "b.vsdx");
    held(0, "deleted");
    undo(&mut s);
    save_loose(&mut s);
    held(1, "undone");
    shift(&mut s, "R", 1.0, 0.0);
    save_loose(&mut s);
    held(1, "another shape moved");
    shift(&mut s, "A", 0.5, 0.0);
    save_loose(&mut s);
    held(1, "the frame moved");
    delete(&mut s, "A");
    save_loose(&mut s);
    held(0, "deleted again");
    undo(&mut s);
    save_loose(&mut s);
    held(1, "undone again");
    let ids = ["A", "R"].map(|name| id_of(s.document().unwrap(), 0, name));
    run(&mut s, "shape.group", json!({ "ids": ids }));
    save_loose(&mut s);
    held(1, "in a group");
    undo(&mut s);
    save_loose(&mut s);
    held(1, "out of it again");
    assert_eq!(shown(&dir, "b.vsdx", "A"), Some(png(REPLACEMENT)));
}

/// What no element named when the drawing was read is the file's own, in the `.odg` and in an `.odg` made by way of a `.diacraft` file.
#[test]
fn an_entry_that_nobody_named_stays_by_way_of_a_diacraft_file_too() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &both().bytes());
    delete(&mut s, "O");
    save_as(&mut s, &dir, "b.diacraft");
    let mut native = Session::isolated();
    run(&mut native, "file.open", json!({ "path": dir.path("b.diacraft") }));
    let by_way = save_as(&mut native, &dir, "c.odg");
    let mut own = open_bytes_in(&dir, "d.odg", &both().bytes());
    delete(&mut own, "O");
    save(&mut own);
    for (what, bytes) in [("by way of a .diacraft file", by_way), ("the drawing's own file", dir.read("d.odg"))] {
        assert_eq!(part_bytes(&bytes, "Object 9/content.xml").as_deref(), Some(NOBODY.as_bytes()), "{what}");
        assert_eq!(part_bytes(&bytes, "Pictures/loose.png"), Some(png(LOOSE)), "{what}");
        assert_object(&bytes, false, what);
        assert!(!part_names(&bytes).iter().any(|name| name.contains("Object 1")), "{what}: {:?}", part_names(&bytes));
    }
}

/// The object that a paragraph of a deleted text box holds, in the `.odg` and in a `.diacraft` file made before the `.odg` was saved.
#[test]
fn the_object_in_the_text_of_a_deleted_text_box_goes_with_it() {
    let text = format!("<draw:text-box><text:p>see {}</text:p></draw:text-box>", frame("N", 0, &object()));
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &drawing(&[frame("T", 9, &text)]).bytes());
    delete(&mut s, "T");
    save(&mut s);
    assert_object(&dir.read("a.odg"), false, "the .odg");

    let mut s = open_bytes_in(&dir, "c.odg", &drawing(&[frame("T", 9, &text)]).bytes());
    assert_object(&save_as(&mut s, &dir, "with.diacraft"), true, "with the text box");
    let mut s = open_bytes_in(&dir, "c.odg", &drawing(&[frame("T", 9, &text)]).bytes());
    delete(&mut s, "T");
    assert_object(&save_as(&mut s, &dir, "without.diacraft"), false, "made before a save of the .odg");
}
