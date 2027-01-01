//! An object that an undo brings back after a save took it out of the file: its frame is written from the markup the drawing keeps, and its
//! entries and their manifest rows are put into the package again, under their old names or, where the file has given one to another object, under the next number. Nothing is written half.

use std::sync::Arc;

use diacraft_doc::package::NamedLeads;
use diacraft_doc::{Document, RawNode, SharedVec};
use diacraft_odg::{SaveNote, objects_that_came_back};

use crate::package::flat::{Flat, base64_lines};
use crate::support::build::{DRAWING, manifest, write};
use crate::support::drawing::Drawing;
use crate::write::package::write_picture::{entry_names, frame_of, manifest_rows, named, save, shown};
use crate::write::plan::deleted_entries::{OBJECT, drawing, frame, image, object, object_files, without};
use crate::write::plan::write_core::{Open, PNG, open, open_bytes, part, part_bytes};

const CHART: &str = "application/vnd.oasis.opendocument.chart";

/// The `draw:object` of a frame as the reader keeps it, and the picture that stands for it.
type KeptObject = (Vec<RawNode>, Option<(Vec<u8>, Option<String>)>);

/// The package of `d` whose manifest has a row for the folder of the object too, as LibreOffice writes one.
fn with_folder_row(d: &Drawing) -> Vec<u8> {
    let mut files = d.files();
    let media = |name: &str| if name.starts_with("ObjectReplacements/") { "application/x-openoffice-gdimetafile" } else { "text/xml" };
    let mut rows: Vec<(String, &str)> = files.iter().map(|(name, _)| (name.clone(), media(name))).collect();
    rows.push(("Object 1/".to_owned(), CHART));
    let rows: Vec<(&str, &str)> = rows.iter().map(|(name, media)| (name.as_str(), *media)).collect();
    files.push(("META-INF/manifest.xml".to_owned(), manifest(DRAWING, &rows).into_bytes()));
    write(Some(DRAWING), &files)
}

/// The object in the frame `a`, and the frame `b` with a picture.
fn with_object() -> Open {
    let mut files = object_files();
    files.push(("Pictures/b.png", &PNG[..]));
    open_bytes(with_folder_row(&drawing(&[frame("a", 2, &object()), frame("b", 6, &image("Pictures/b.png"))], &files)))
}

/// The file of `o` after a save of it as `doc`.
#[track_caller]
fn saved(doc: &Document, o: &Open) -> Open {
    let done = save(doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    let lost = done.notes.iter().filter(|note| matches!(note, SaveNote::NewShapeUnwritten { .. })).count();
    assert_eq!(lost, 0, "{:?}", done.notes);
    Open { bytes: done.bytes, doc: doc.clone(), index: done.index }
}

/// The rows of the manifest whose paths hold `needle`, each with its media type, in the order of the paths.
fn rows(bytes: &[u8], needle: &str) -> Vec<(String, String)> {
    let value = |row: &str, attribute: &str| row.split_once(attribute).and_then(|(_, rest)| rest.split('"').nth(1)).unwrap_or_default().to_owned();
    let all = manifest_rows(bytes).into_iter().map(|row| (value(&row, "manifest:full-path="), value(&row, "manifest:media-type=")));
    let mut rows: Vec<(String, String)> = all.filter(|(path, _)| path.contains(needle)).collect();
    rows.sort_unstable();
    rows
}

/// The `draw:object` of the frame `name`, as the reader keeps it, and the picture that stands for it.
fn object_of(doc: &Document, name: &str) -> KeptObject {
    let shape = named(doc, name);
    (shape.ext.get().unwrap().odf.kept.kept.iter().map(|placed| placed.node.clone()).collect(), shown(shape))
}

/// V74, the first two sentences.
#[test]
fn an_object_that_an_undo_brought_back_is_in_the_file_again_with_its_entries_and_rows() {
    let o = with_object();
    let gone = saved(&without(&o.doc, &["a"]), &o);
    assert!(rows(&gone.bytes, "Object").is_empty() && !entry_names(&gone.bytes).iter().any(|name| name.contains("Object")));

    let back = saved(&o.doc, &gone);
    for (name, text) in OBJECT {
        assert_eq!(part_bytes(&back.bytes, name), text.as_bytes(), "{name}");
    }
    assert_eq!(rows(&back.bytes, "Object"), rows(&o.bytes, "Object"), "the row of the folder among them, each with the media type it had");
    let read = open_bytes(back.bytes.clone());
    assert_eq!(object_of(&read.doc, "a"), object_of(&o.doc, "a"));
    assert_eq!(part_bytes(&back.bytes, "Pictures/b.png"), PNG);
    let again = save(&o.doc, &back.bytes, &back.index).unwrap();
    assert!(!again.edited, "the drawing is the file's again");
    // Deleted once more, it goes as it went.
    let gone = saved(&without(&o.doc, &["a"]), &back);
    assert!(rows(&gone.bytes, "Object").is_empty() && !entry_names(&gone.bytes).iter().any(|name| name.contains("Object")));
}

/// The entries of an object are the file's: they come back with the bytes they had, whatever those are, as in an object that a password keeps shut or that another program wrote as no XML.
#[test]
fn an_object_whose_entries_are_no_xml_comes_back_with_the_bytes_it_had() {
    let twice = &b"<office:document-styles a=\"1\" a=\"2\"/>"[..];
    for (content, styles) in [(&b"\x93\x01\xffCIPHER<TEXT"[..], &b""[..]), (&b"<office:document-content>"[..], twice)] {
        let files = [(OBJECT[0].0, content), (OBJECT[1].0, styles), (OBJECT[2].0, OBJECT[2].1.as_bytes())];
        let o = open_bytes(with_folder_row(&drawing(&[frame("a", 2, &object())], &files)));
        let gone = saved(&without(&o.doc, &["a"]), &o);
        assert!(!entry_names(&gone.bytes).iter().any(|name| name.contains("Object")));
        let back = saved(&o.doc, &gone);
        for (name, bytes) in files {
            assert_eq!(part_bytes(&back.bytes, name), bytes, "{name}");
        }
        assert_eq!(rows(&back.bytes, "Object"), rows(&o.bytes, "Object"));
        assert_eq!(object_of(&open_bytes(back.bytes).doc, "a"), object_of(&o.doc, "a"));
    }
}

/// An object with no picture to stand for it, and a table with a preview of its own: neither has a picture that DiaCraft draws.
#[test]
fn an_object_with_no_picture_and_a_table_come_back_whole() {
    let table = "<table:table table:name=\"T\">\
         <table:table-row><table:table-cell><text:p>Salary</text:p></table:table-cell></table:table-row></table:table>";
    let bare = "<draw:object xlink:href=\"./Object 1\"/>".to_owned();
    let preview = format!("{table}{}", image("Pictures/TablePreview1.svm"));
    for inside in [bare, table.to_owned(), preview] {
        // (The entries that `inside` does not name are the file's own, and stay all along.)
        let mut files = object_files();
        files.truncate(2);
        files.push(("Pictures/TablePreview1.svm", &b"PREVIEW-BYTES"[..]));
        let o = open(&drawing(&[frame("a", 2, &inside), frame("b", 6, "<draw:text-box/>")], &files));
        let back = saved(&o.doc, &saved(&without(&o.doc, &["a"]), &o));
        let content = part(&back.bytes, "content.xml");
        assert_eq!(object_of(&open_bytes(back.bytes.clone()).doc, "a"), object_of(&o.doc, "a"), "{inside}: {content}");
        for (name, bytes) in &files {
            assert_eq!(part_bytes(&back.bytes, name), *bytes, "{inside}: {name}");
        }
        assert_eq!(frame_of(&content, "a").contains("<draw:image"), inside.contains("<draw:image"), "{inside}: no image is made for it");
    }
}

/// V74, the last sentence: another object took the name in between.
#[test]
fn an_object_whose_name_was_taken_comes_back_under_the_next_number() {
    let o = with_object();
    let mut other = object_files();
    other[0].1 = &b"<office:document-content office:version=\"1.3\"/>"[..];
    other[2].1 = &b"ANOTHER-REPLACEMENT"[..];
    other.push(("Pictures/b.png", &PNG[..]));
    let taken = open_bytes(with_folder_row(&drawing(&[frame("new", 2, &object()), frame("b", 6, &image("Pictures/b.png"))], &other)));
    // The drawing holds the new object beside the undone one: each under the name it was made with.
    let mut doc = taken.doc.clone();
    let mut undone = named(&o.doc, "a").clone();
    undone.id = 40;
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    page.shapes.push(Arc::new(undone));
    doc.parts = o.doc.parts.clone();
    doc.named_leads = NamedLeads::of(&doc);
    let page_id = doc.pages.get(0).unwrap().id;
    assert!(objects_that_came_back(&doc).contains(&(page_id, 40)));

    let back = saved(&doc, &taken);
    for (name, bytes) in other.iter().take(3) {
        assert_eq!(part_bytes(&back.bytes, name), *bytes, "{name} is the new object's");
    }
    for (name, text) in OBJECT {
        assert_eq!(part_bytes(&back.bytes, &name.replace("Object 1", "Object 2")), text.as_bytes(), "{name} of the undone one");
    }
    let content = part(&back.bytes, "content.xml");
    let (new, undone) = (frame_of(&content, "new"), frame_of(&content, "a"));
    assert!(new.contains("\"./Object 1\"") && new.contains("ObjectReplacements/Object 1\"") && !new.contains("Object 2"), "{new}");
    assert!(undone.contains("\"./Object 2\"") && undone.contains("ObjectReplacements/Object 2\"") && !undone.contains("Object 1"), "{undone}");
    let as_it_was = rows(&back.bytes, "Object 2").into_iter().map(|(path, media)| (path.replace("Object 2", "Object 1"), media));
    assert_eq!(as_it_was.collect::<Vec<_>>(), rows(&o.bytes, "Object 1"));
}

/// The entries that two frames named are put back once, and one that the file has still is left as it is.
#[test]
fn an_object_that_another_frame_shows_still_is_put_back_beside_it() {
    let o = open(&drawing(&[frame("a", 2, &object()), frame("b", 6, &object())], &object_files()));
    for deleted in [&["a"][..], &["a", "b"]] {
        let back = saved(&o.doc, &saved(&without(&o.doc, deleted), &o));
        let objects = entry_names(&back.bytes).into_iter().filter(|name| name.contains("Object")).count();
        assert_eq!(objects, OBJECT.len(), "{deleted:?}: {:?}", entry_names(&back.bytes));
        for (name, text) in OBJECT {
            assert_eq!(part_bytes(&back.bytes, name), text.as_bytes(), "{deleted:?}: {name}");
        }
        assert_eq!(object_of(&open_bytes(back.bytes.clone()).doc, "a"), object_of(&o.doc, "a"), "{deleted:?}");
    }
}

/// An object in a group that was deleted.
#[test]
fn an_object_comes_back_with_its_group() {
    let group = format!("<draw:g draw:name=\"g\">{}{}</draw:g>", frame("x", 2, "<draw:text-box/>"), frame("o", 6, &object()));
    let o = open(&drawing(&[group, frame("b", 9, "<draw:text-box/>")], &object_files()));
    let back = saved(&o.doc, &saved(&without(&o.doc, &["g"]), &o));
    let content = part(&back.bytes, "content.xml");
    let object = frame_of(&content, "o");
    assert!(object.contains("\"./Object 1\"") && object.contains("ObjectReplacements/Object 1\""), "{content}");
    for (name, text) in OBJECT {
        assert_eq!(part_bytes(&back.bytes, name), text.as_bytes(), "{name}");
    }
}

/// An entry is missing in the drawing, or the object is a copy: it is told by no one, and the caller refuses it.
#[test]
fn an_object_with_an_entry_missing_and_a_copy_are_not_told_as_ones_that_came_back() {
    let o = with_object();
    let page_id = o.doc.pages.get(0).unwrap().id;
    let a = named(&o.doc, "a").id;
    assert!(objects_that_came_back(&o.doc).contains(&(page_id, a)));
    let mut less = o.doc.clone();
    less.parts = SharedVec::from_vec(o.doc.parts.iter().filter(|part| !part.name.starts_with("Object 1/")).cloned().collect());
    assert!(objects_that_came_back(&less).is_empty());
    let mut copied = o.doc.clone();
    let mut copy = named(&o.doc, "a").clone();
    copy.id = 50;
    Arc::make_mut(copied.pages.get_mut(0).unwrap()).shapes.push(Arc::new(copy));
    assert!(!objects_that_came_back(&copied).contains(&(page_id, 50)));
}

/// A flat drawing holds each object whole in its frame, so there is nothing to take out of a package and nothing to put back.
#[test]
fn an_object_of_a_flat_drawing_comes_back_in_its_frame() {
    let inside = format!(
        "<draw:object><office:document office:mimetype=\"{CHART}\" office:version=\"1.3\">\
         <office:body><office:chart/></office:body></office:document></draw:object>\
         <draw:image><office:binary-data>{}</office:binary-data></draw:image>",
        base64_lines(&PNG, 72, "\n")
    );
    let o = open_bytes(Flat::of(&Drawing::a4().page(&format!("{}{}", frame("a", 2, &inside), frame("b", 6, "<draw:text-box/>")))).bytes());
    let (page_id, a) = (o.doc.pages.get(0).unwrap().id, named(&o.doc, "a").id);
    assert!(objects_that_came_back(&o.doc).contains(&(page_id, a)), "told by its place: it names no entry");
    let gone = saved(&without(&o.doc, &["a"]), &o);
    assert!(!String::from_utf8(gone.bytes.clone()).unwrap().contains("office:chart"));
    let back = saved(&o.doc, &gone);
    assert_eq!(object_of(&open_bytes(back.bytes).doc, "a"), object_of(&o.doc, "a"));
}
