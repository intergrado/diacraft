//! A copy of an embedded object, a table or a picture of the file, in a save into it and in a whole new file (the bullet on flips,
//! item 6): the copy is a frame with entries of its own, each named by one frame and by the manifest once, and the first one's stay as they were.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Document, Shape, Text, TextPart};
use diacraft_odg::{Limits, SaveNote, WriteError, WriteOptions, objects_held_whole, read, write_with};

use crate::package::flat::{Flat, base64_lines};
use crate::package::flat_write::small_png;
use crate::support::build::{DRAWING, manifest, write};
use crate::support::drawing::Drawing;
use crate::write::package::write_picture::{entry_names, frame_of, manifest_rows, named, pictures_of, save, save_with, shown};
use crate::write::plan::deleted_entries::{OBJECT, drawing, frame, image, object, object_files, without};
use crate::write::plan::write_core::{Open, PNG, num_of, open_bytes, part, part_bytes, set_num, set_num_new};
use crate::write::shapes::write_new::push_shape;

const CHART: &str = "application/vnd.oasis.opendocument.chart";

/// A metafile of LibreOffice's own, which DiaCraft does not draw.
const SVM: &[u8] = b"VCLMTF\x01\x00 a metafile that nobody here draws";

/// A table whose cell holds a list with an id, and a second list that goes on with its numbers, as LibreOffice writes them.
const TABLE: &str = "<table:table table:name=\"T\"><table:table-row><table:table-cell><text:list xml:id=\"list7\"><text:list-item><text:p>Salary</text:p></text:list-item></text:list>\
     <text:list text:continue-list=\"list7\"><text:list-item><text:p>Bonus</text:p></text:list-item></text:list></table:table-cell></table:table-row></table:table>";

/// The package of `d` whose manifest has a row for the folder of each object too, as LibreOffice writes one.
fn with_folder_rows(d: &Drawing) -> Open {
    let mut files = d.files();
    let media = |name: &str| if name.starts_with("ObjectReplacements/") { "application/x-openoffice-gdimetafile" } else { "text/xml" };
    let mut rows: Vec<(String, &str)> = files.iter().map(|(name, _)| (name.clone(), media(name))).collect();
    let mut folders: Vec<String> =
        files.iter().filter_map(|(name, _)| Some(format!("{}/", name.strip_prefix("Object ")?.split_once('/')?.0))).collect();
    folders.sort_unstable();
    folders.dedup();
    rows.extend(folders.into_iter().map(|number| (format!("Object {number}"), CHART)));
    let rows: Vec<(&str, &str)> = rows.iter().map(|(name, media)| (name.as_str(), *media)).collect();
    files.push(("META-INF/manifest.xml".to_owned(), manifest(DRAWING, &rows).into_bytes()));
    open_bytes(write(Some(DRAWING), &files))
}

/// The frames `a` with `Object 1` and `c` with `Object 3`.
fn v12() -> Open {
    let mut files = object_files();
    files.push(("Object 3/content.xml", &b"<office:document-content office:version=\"1.3\"/>"[..]));
    files.push(("ObjectReplacements/Object 3", &b"THE-THIRD-REPLACEMENT"[..]));
    with_folder_rows(&drawing(&[frame("a", 2, &object()), frame("c", 6, &object().replace("Object 1", "Object 3"))], &files))
}

/// `doc` with a copy of the shape `from` named `name`, 5 inches to the right.
fn copied(o: &Open, doc: &Document, from: &str, name: &str) -> Document {
    let mut doc = doc.clone();
    let used = doc.pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).max().unwrap();
    let mut copy = Shape::clone(named(&doc, from));
    copy.id = used.max(o.index.next_id(0).unwrap()) + 1;
    (copy.name, copy.name_u) = (Some(Arc::from(name)), Some(Arc::from(name)));
    let x = num_of(&copy, "PinX");
    set_num(&mut copy, "PinX", x + 5.0);
    push_shape(&mut doc, copy);
    doc
}

/// The file of `o` after a save of it as `doc`, which writes all that each new shape holds.
#[track_caller]
fn saved(doc: &Document, o: &Open) -> Open {
    let done = save(doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    let lost = done.notes.iter().filter(|note| matches!(note, SaveNote::NewShapeUnwritten { .. } | SaveNote::ObjectStandIn { .. })).count();
    assert_eq!(lost, 0, "{:?}", done.notes);
    let again = save(doc, &done.bytes, &done.index).unwrap();
    assert!(!again.edited, "a second save is no edit");
    Open { bytes: done.bytes, doc: doc.clone(), index: done.index }
}

/// How often each reference of `content.xml` and each row of the manifest of the package names an entry of an object, by the name of its folder or file.
fn names(bytes: &[u8]) -> (BTreeMap<String, usize>, BTreeMap<String, usize>) {
    let quoted = |text: &str, before: &str| -> Vec<String> {
        text.split(before).skip(1).filter_map(|rest| rest.split('"').next()).map(|name| name.trim_start_matches("./").to_owned()).collect()
    };
    let count = |all: Vec<String>| {
        let mut out = BTreeMap::new();
        for name in all.into_iter().filter(|name| name.contains("Object ")) {
            *out.entry(name).or_default() += 1;
        }
        out
    };
    let rows = manifest_rows(bytes).concat();
    (count(quoted(&part(bytes, "content.xml"), "xlink:href=\"")), count(quoted(&rows, "manifest:full-path=\"")))
}

/// Every object of the package is named by one frame and has a row for each of its entries, once, and no entry of an object is left that no frame names.
#[track_caller]
fn assert_each_named_once(bytes: &[u8], objects: &[&str]) {
    let (frames, rows) = names(bytes);
    let of_objects: Vec<&str> = frames.keys().map(String::as_str).filter(|name| !name.starts_with("ObjectReplacements/")).collect();
    assert_eq!(of_objects, objects);
    assert!(frames.values().all(|count| *count == 1), "{frames:?}");
    assert!(rows.values().all(|count| *count == 1), "{rows:?}");
    for entry in entry_names(bytes).into_iter().filter(|name| name.contains("Object ")) {
        assert!(rows.contains_key(&entry), "{entry} has no row: {rows:?}");
        let named = frames.keys().any(|name| entry == *name || entry.strip_prefix(name.as_str()).is_some_and(|rest| rest.starts_with('/')));
        assert!(named, "{entry} is named by no frame: {frames:?}");
    }
}

/// The media type of the row `path`.
fn media_of(bytes: &[u8], path: &str) -> Option<String> {
    let row = manifest_rows(bytes).into_iter().find(|row| row.contains(&format!("manifest:full-path=\"{path}\"")))?;
    Some(row.split_once("manifest:media-type=\"")?.1.split('"').next()?.to_owned())
}

#[track_caller]
fn whole_file(doc: &Document) -> Vec<u8> {
    let done = write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    assert!(!done.notes.iter().any(|note| matches!(note, SaveNote::NewShapeUnwritten { .. } | SaveNote::ObjectStandIn { .. })), "{:?}", done.notes);
    done.bytes
}

// ---- a save into the file -------------------------------------------------------------------------------------------------------------

#[test]
fn v12_a_copy_of_an_object_has_a_folder_a_picture_and_rows_of_its_own_under_the_number_above_every_one() {
    let o = v12();
    let copy = saved(&copied(&o, &o.doc, "a", "copy"), &o);
    for (name, text) in OBJECT {
        assert_eq!(part_bytes(&copy.bytes, name), text.as_bytes(), "{name} is as it was");
        assert_eq!(part_bytes(&copy.bytes, &name.replace("Object 1", "Object 4")), text.as_bytes(), "{name} of the copy");
    }
    assert_each_named_once(&copy.bytes, &["Object 1", "Object 3", "Object 4"]);
    assert_eq!(media_of(&copy.bytes, "Object 4/").as_deref(), Some(CHART), "the row of the folder says what kind of object it holds");
    let content = part(&copy.bytes, "content.xml");
    let (first, second) = (frame_of(&content, "a"), frame_of(&content, "copy"));
    assert!(first.contains("\"./Object 1\"") && first.contains("ObjectReplacements/Object 1\"") && !first.contains("Object 4"), "{first}");
    assert!(second.contains("\"./Object 4\"") && second.contains("ObjectReplacements/Object 4\"") && !second.contains("Object 1"), "{second}");
    assert_eq!(second.matches("<draw:image").count(), 1, "{second}");

    // The file opened again: a copy of the copy, and the first one deleted.
    let read = open_bytes(copy.bytes);
    assert_eq!(shown(named(&read.doc, "copy")), shown(named(&o.doc, "a")));
    let next = saved(&without(&copied(&read, &read.doc, "copy", "third"), &["a"]), &read);
    assert_each_named_once(&next.bytes, &["Object 3", "Object 4", "Object 5"]);
}

/// Three copies in one save, each deleted again in the session: the entries of each go with it, and an undo of a delete gives it entries again.
#[test]
fn the_entries_of_a_copy_go_with_it_and_come_back_with_an_undo() {
    let o = v12();
    let three = ["x", "y", "z"].iter().fold(o.doc.clone(), |doc, name| copied(&o, &doc, "a", name));
    let all = saved(&three, &o);
    assert_each_named_once(&all.bytes, &["Object 1", "Object 3", "Object 4", "Object 5", "Object 6"]);
    let less = saved(&without(&three, &["y"]), &all);
    assert_each_named_once(&less.bytes, &["Object 1", "Object 3", "Object 4", "Object 6"]);
    let back = saved(&three, &less);
    assert_each_named_once(&back.bytes, &["Object 1", "Object 3", "Object 4", "Object 6", "Object 7"]);
    // The object the copies were made of goes, and they keep theirs.
    let alone = saved(&without(&three, &["a", "c"]), &back);
    assert_each_named_once(&alone.bytes, &["Object 4", "Object 6", "Object 7"]);
    let read = open_bytes(alone.bytes);
    for name in ["x", "y", "z"] {
        assert!(objects_held_whole(&read.doc).contains(&(read.doc.pages.get(0).unwrap().id, named(&read.doc, name).id)), "{name}");
    }
}

/// An OLE object, which is a file and no folder, an object with no picture, one whose picture DiaCraft does not draw, and a picture of the object that stands under `Pictures/`.
#[test]
fn a_copy_of_every_kind_of_object_is_whole() {
    let ole = "<draw:object-ole xlink:href=\"./Object 2\" xlink:type=\"simple\"/>";
    let cases = [
        ("an OLE object", format!("{ole}{}", image("./ObjectReplacements/Object 2")), "Object 3", Some("ObjectReplacements/Object 3")),
        ("an object with no picture", "<draw:object xlink:href=\"./Object 1\"/>".to_owned(), "Object 3", None),
        ("a picture nobody draws", format!("{ole}{}", image("./ObjectReplacements/Object 1")), "Object 3", Some("ObjectReplacements/Object 3")),
        ("a picture beside the others", format!("{ole}{}", image("Pictures/o.png")), "Object 3", Some("Pictures/Object 3")),
    ];
    for (what, inside, object, picture) in cases {
        let files: Vec<(&str, &[u8])> = vec![
            ("Object 1/content.xml", b"<office:document-content/>"),
            ("ObjectReplacements/Object 1", SVM),
            ("Object 2", b"an OLE file"),
            ("ObjectReplacements/Object 2", &PNG),
            ("Pictures/o.png", &PNG),
        ];
        let o = open_bytes(drawing(&[frame("a", 2, &inside)], &files).bytes());
        let copy = saved(&copied(&o, &o.doc, "a", "copy"), &o);
        let content = part(&copy.bytes, "content.xml");
        let made = frame_of(&content, "copy");
        assert!(made.contains(&format!("\"./{object}\"")), "{what}: {made}");
        assert_eq!(made.contains("<draw:image"), picture.is_some(), "{what}: {made}");
        for (name, bytes) in &files {
            assert_eq!(part_bytes(&copy.bytes, name), *bytes, "{what}: {name} is as it was");
        }
        if let Some(picture) = picture {
            assert!(made.contains(&format!("{picture}\"")), "{what}: {made}");
            assert_eq!(Some(part_bytes(&copy.bytes, picture)), shown(named(&o.doc, "a")).map(|(bytes, _)| bytes), "{what}");
        }
        assert_eq!(shown(named(&open_bytes(copy.bytes).doc, "copy")), shown(named(&o.doc, "a")), "{what}");
    }
}

/// Other programs name a picture for an object and write none: the object is whole without it, and its copy and the frame of a whole new file name it again.
#[test]
fn an_object_whose_picture_the_file_names_and_lacks_is_copied() {
    let o = open_bytes(drawing(&[frame("a", 2, &object())], &object_files()[..2]).bytes());
    let doc = copied(&o, &o.doc, "a", "copy");
    let into_the_file = saved(&doc, &o).bytes;
    for (bytes, what) in [(&into_the_file, "a save into the file"), (&whole_file(&doc), "a whole new file")] {
        let content = part(bytes, "content.xml");
        for (name, object) in [("a", "\"./Object 1\""), ("copy", "\"./Object 2\"")] {
            let made = frame_of(&content, name);
            assert!(made.contains(object) && made.contains("ObjectReplacements/Object 1\""), "{what}: {made}");
        }
        assert_eq!(part_bytes(bytes, "Object 2/content.xml"), OBJECT[0].1.as_bytes(), "{what}");
        assert!(!entry_names(bytes).iter().any(|name| name.starts_with("ObjectReplacements/")), "{what}: no entry is made of it");
    }
}

/// A table is its markup alone. The copy has a preview of its own and none of the ids, which name the elements of the first one.
#[test]
fn a_copy_of_a_table_has_its_words_and_no_id_of_the_first() {
    let o = open_bytes(
        drawing(&[frame("a", 2, &format!("{TABLE}{}", image("Pictures/TablePreview1.svm")))], &[("Pictures/TablePreview1.svm", SVM)]).bytes(),
    );
    let copy = saved(&copied(&o, &o.doc, "a", "copy"), &o);
    let content = part(&copy.bytes, "content.xml");
    let (first, second) = (frame_of(&content, "a"), frame_of(&content, "copy"));
    assert!(first.contains("xml:id=\"list7\"") && first.contains("text:continue-list=\"list7\""), "{first}");
    assert!(second.contains("Salary") && second.contains("Bonus") && !second.contains("list7"), "{second}");
    assert_eq!(content.matches("xml:id=\"list7\"").count(), 1);
    assert!(second.contains("Pictures/TablePreview1 2.svm\""), "{second}");
    assert_eq!(part_bytes(&copy.bytes, "Pictures/TablePreview1 2.svm"), SVM);
}

/// A picture in the cell of a table that a frame of the page shows too: the copy of the table has one of its own.
#[test]
fn a_copy_of_a_table_with_a_picture_that_a_frame_shows_too_has_the_picture() {
    let cell = format!("<text:p>{}</text:p>", frame("in", 0, &image("Pictures/p.png")));
    let table = format!("<table:table table:name=\"T\"><table:table-row><table:table-cell>{cell}</table:table-cell></table:table-row></table:table>");
    let o = open_bytes(drawing(&[frame("a", 2, &table), frame("b", 6, &image("Pictures/p.png"))], &[("Pictures/p.png", &PNG)]).bytes());
    let copy = saved(&copied(&o, &o.doc, "a", "copy"), &o);
    let content = part(&copy.bytes, "content.xml");
    assert!(content.contains("\"Pictures/p 2.png\""), "{content}");
    assert_eq!((part_bytes(&copy.bytes, "Pictures/p.png"), part_bytes(&copy.bytes, "Pictures/p 2.png")), (PNG.to_vec(), PNG.to_vec()));
}

/// A frame that names an object the package lacks keeps its number: a copy of another object is not put under it.
#[test]
fn the_number_that_a_broken_frame_names_is_taken() {
    let broken = "<draw:object xlink:href=\"./Object%209\"/>";
    let o = open_bytes(drawing(&[frame("a", 2, &object()), frame("broken", 6, broken)], &object_files()).bytes());
    let copy = saved(&copied(&o, &o.doc, "a", "copy"), &o);
    assert!(frame_of(&part(&copy.bytes, "content.xml"), "copy").contains("\"./Object 10\""));
}

/// Copies past what a package may hold are a limit, said before one of them is compressed, and one fewer is saved.
#[test]
fn copies_past_the_bytes_and_the_entries_a_package_may_hold_are_a_limit() {
    let large = vec![b'x'; 200_000];
    let files: Vec<(&str, &[u8])> = vec![("Object 1/content.xml", &large)];
    let o = open_bytes(drawing(&[frame("a", 2, "<draw:object xlink:href=\"./Object 1\"/>")], &files).bytes());
    let used: u64 = entry_names(&o.bytes).iter().map(|name| part_bytes(&o.bytes, name).len() as u64).sum();
    let entries = entry_names(&o.bytes).len();
    let with = |limits: Limits, copies: usize| {
        let doc = (0..copies).fold(o.doc.clone(), |doc, n| copied(&o, &doc, "a", &format!("copy{n}")));
        save_with(&doc, &o.bytes, &o.index, limits)
    };
    let (mut bytes, mut parts) = (Limits::default(), Limits::default());
    // (Room for what the save adds of its own, which is less than one more object.)
    bytes.container.max_package_bytes = used + 3 * 200_000 + 100_000;
    parts.container.max_parts = entries + 4;
    for (limits, word) in [(bytes, "bytes in a package"), (parts, "entries a package may hold")] {
        assert!(with(limits.clone(), 3).is_ok(), "{word}: three fit");
        match with(limits, 5) {
            Err(WriteError::Limit { what, .. }) => assert!(what.contains(word), "{what}"),
            other => panic!("{word}: five are past the limit: {:?}", other.map(|written| written.bytes.len())),
        }
    }
}

/// An object with a file the drawing does not hold is no object a save can write: it says so and writes nothing.
#[test]
fn a_copy_of_an_object_that_lacks_a_file_is_refused_in_words() {
    let o = open_bytes(drawing(&[frame("a", 2, "<draw:object xlink:href=\"./Object 7\"/>")], &[]).bytes());
    let doc = copied(&o, &o.doc, "a", "copy");
    assert!(objects_held_whole(&doc).is_empty());
    match save(&doc, &o.bytes, &o.index) {
        Err(WriteError::Unsupported(words)) => assert!(words.contains("lacks one of its own files"), "{words}"),
        other => panic!("not a refusal in words: {:?}", other.map(|written| part(&written.bytes, "content.xml"))),
    }
}

/// A flat drawing holds an object in its frame: a copy holds it too.
#[test]
fn a_copy_of_an_object_of_a_flat_drawing_holds_the_object_in_its_frame() {
    let inside = format!(
        "<draw:object><office:document office:mimetype=\"{CHART}\" office:version=\"1.3\">\
         <office:body><office:chart>INLINE</office:chart></office:body></office:document></draw:object>\
         <draw:image><office:binary-data>{}</office:binary-data></draw:image>",
        base64_lines(&PNG, 72, "\n")
    );
    let o = open_bytes(Flat::of(&Drawing::a4().page(&frame("a", 2, &inside))).bytes());
    let copy = saved(&copied(&o, &o.doc, "a", "copy"), &o);
    assert_eq!(String::from_utf8(copy.bytes.clone()).unwrap().matches("INLINE").count(), 2);
    assert_eq!(shown(named(&open_bytes(copy.bytes).doc, "copy")), shown(named(&o.doc, "a")));
}

// ---- words and flips on an object of the file -----------------------------------------------------------------------------------------

fn with_words(doc: &Document, name: &str, words: &str) -> Document {
    let mut doc = doc.clone();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let at = page.shapes.iter().position(|shape| shape.name_u.as_deref() == Some(name)).unwrap();
    let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }));
    doc
}

fn words_of(doc: &Document, name: &str) -> String {
    let parts = named(doc, name).text.as_ref().map(|text| text.parts.clone()).unwrap_or_default();
    parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(chars.trim_end().to_owned()) } else { None }).collect()
}

#[test]
fn words_typed_on_an_object_of_the_file_ride_in_diacrafts_data_and_the_object_stays() {
    let o = v12();
    let typed = with_words(&o.doc, "a", "The third quarter");
    let done = save(&typed, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    assert!(
        done.notes.iter().any(|note| matches!(note, SaveNote::ObjectWords { .. })),
        "the save says that other programs do not show them: {:?}",
        done.notes
    );
    assert_each_named_once(&done.bytes, &["Object 1", "Object 3"]);
    for (name, text) in OBJECT {
        assert_eq!(part_bytes(&done.bytes, name), text.as_bytes(), "{name}");
    }
    let content = part(&done.bytes, "content.xml");
    let made = frame_of(&content, "a");
    assert!(made.contains("\"./Object 1\"") && !made.contains("<text:p>The third quarter"), "{made}");
    let read = open_bytes(done.bytes.clone());
    assert_eq!(words_of(&read.doc, "a"), "The third quarter");
    assert!(!save(&typed, &done.bytes, &done.index).unwrap().edited);
    // Typed over, and taken off, in the file opened again.
    for words in ["The fourth", ""] {
        let doc = if words.is_empty() { with_no_words(&read.doc, "a") } else { with_words(&read.doc, "a", words) };
        let next = save(&doc, &read.bytes, &read.index).unwrap();
        assert_each_named_once(&next.bytes, &["Object 1", "Object 3"]);
        assert_eq!(words_of(&open_bytes(next.bytes).doc, "a"), words);
    }
}

fn with_no_words(doc: &Document, name: &str) -> Document {
    let mut doc = with_words(doc, name, "");
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let at = page.shapes.iter().position(|shape| shape.name_u.as_deref() == Some(name)).unwrap();
    Arc::make_mut(page.shapes.get_mut(at).unwrap()).text = None;
    doc
}

/// A flip of an object of the file, and of a copy: the frame says none, since no program draws an object mirrored, and DiaCraft reads it from its data.
#[test]
fn a_flip_of_an_object_and_of_a_copy_ride_in_diacrafts_data() {
    let o = v12();
    for (across, down) in [(1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        for (what, doc) in [("the file's own", o.doc.clone()), ("a copy", copied(&o, &o.doc, "a", "copy"))] {
            let name = if what == "a copy" { "copy" } else { "a" };
            let mut flipped = doc.clone();
            let page = Arc::make_mut(flipped.pages.get_mut(0).unwrap());
            let at = page.shapes.iter().position(|shape| shape.name_u.as_deref() == Some(name)).unwrap();
            let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
            for (cell, value) in [("FlipX", across), ("FlipY", down)].into_iter().filter(|(_, value)| *value != 0.0) {
                set_num_new(shape, cell, value);
            }
            let done = saved(&flipped, &o);
            let content = part(&done.bytes, "content.xml");
            assert!(!content.contains("style:mirror") && !content.contains("scale ("), "{what}: {content}");
            let read = open_bytes(done.bytes);
            let back = named(&read.doc, name);
            for (cell, wanted) in [("FlipX", across), ("FlipY", down)] {
                assert_eq!(back.sheet.cell(cell).map_or(0.0, |cell| cell.value.as_ref().unwrap().number().unwrap()), wanted, "{what}: {cell}");
            }
            for cell in ["PinX", "PinY", "Width", "Height"] {
                assert!((num_of(back, cell) - num_of(named(&flipped, name), cell)).abs() < 1e-3, "{what}: {cell}");
            }
        }
    }
}

// ---- a whole new file -----------------------------------------------------------------------------------------------------------------

#[test]
fn copies_of_an_object_have_folders_of_their_own_in_a_whole_new_file() {
    let o = v12();
    let doc = ["x", "y"].iter().fold(o.doc.clone(), |doc, name| copied(&o, &doc, "a", name));
    let bytes = whole_file(&doc);
    assert_each_named_once(&bytes, &["Object 1", "Object 3", "Object 4", "Object 5"]);
    for folder in ["Object 1/", "Object 3/", "Object 4/", "Object 5/"] {
        assert_eq!(media_of(&bytes, folder).as_deref(), Some(CHART), "{folder}");
    }
    assert_eq!(part_bytes(&bytes, "Object 5/content.xml"), OBJECT[0].1.as_bytes());
    let (back, _) = read(&bytes, &Limits::default()).unwrap();
    for name in ["a", "x", "y"] {
        assert_eq!(shown(named(&back, name)), shown(named(&o.doc, "a")), "{name}");
    }
}

/// An object with no picture is a frame with its object, and no shape that stands in its place; a table that is copied has its ids once.
#[test]
fn an_object_with_no_picture_and_a_copied_table_are_frames_in_a_whole_new_file() {
    let bare = "<draw:object xlink:href=\"./Object 1\"/>";
    let o = open_bytes(drawing(&[frame("a", 2, bare), frame("t", 6, TABLE)], &object_files()[..2]).bytes());
    let bytes = whole_file(&copied(&o, &o.doc, "t", "u"));
    let content = part(&bytes, "content.xml");
    assert!(frame_of(&content, "a").contains("\"./Object 1\""), "{content}");
    assert_eq!((content.matches("Salary").count(), content.matches("list7\"").count()), (2, 2), "{content}");
    assert_each_named_once(&bytes, &["Object 1"]);
}

// ---- a picture of the file ------------------------------------------------------------------------------------------------------------

/// A StarView picture whose manifest row says `media`, opened.
fn with_svm_of_type(media: &str) -> Open {
    let mut files = drawing(&[frame("a", 2, &image("Pictures/p.svm"))], &[("Pictures/p.svm", SVM)]).files();
    let rows: Vec<(String, &str)> = files.iter().map(|(name, _)| (name.clone(), if name.ends_with(".svm") { media } else { "text/xml" })).collect();
    let rows: Vec<(&str, &str)> = rows.iter().map(|(name, media)| (name.as_str(), *media)).collect();
    files.push(("META-INF/manifest.xml".to_owned(), manifest(DRAWING, &rows).into_bytes()));
    open_bytes(write(Some(DRAWING), &files))
}

/// A picture that DiaCraft does not draw: a copy goes into the file with its bytes and the type the file gives them.
#[test]
fn a_copy_of_a_picture_in_a_format_nobody_draws_is_written_with_its_bytes_and_its_type() {
    let o = with_svm_of_type("image/x-vclgraphic");
    let copy = saved(&copied(&o, &o.doc, "a", "copy"), &o);
    assert_eq!(pictures_of(&copy.bytes), ["Pictures/p.svm", "Pictures/image1.svm"]);
    assert_eq!(part_bytes(&copy.bytes, "Pictures/image1.svm"), SVM);
    assert_eq!(media_of(&copy.bytes, "Pictures/image1.svm").as_deref(), Some("image/x-vclgraphic"));
    assert_eq!(shown(named(&open_bytes(copy.bytes).doc, "copy")), shown(named(&o.doc, "a")));
}

/// A StarView picture to which the file gives no type of its own, as one that came through a `.vsdx` file, gets the type that its bytes say.
#[test]
fn a_copy_of_a_starview_picture_of_no_type_is_written_with_the_type_of_its_bytes() {
    for media in ["application/octet-stream", ""] {
        let o = with_svm_of_type(media);
        let copy = saved(&copied(&o, &o.doc, "a", "copy"), &o);
        assert_eq!(part_bytes(&copy.bytes, "Pictures/image1.svm"), SVM, "{media:?}");
        assert_eq!(media_of(&copy.bytes, "Pictures/image1.svm").as_deref(), Some("image/x-svm"), "{media:?}");
    }
}

/// A file that takes no new picture, because one of its links is broken: a copy names the entry of the picture it was made of, and one that an undo brought back has its old name again.
#[test]
fn a_picture_of_the_file_goes_back_into_a_file_with_a_broken_link() {
    let png = small_png();
    let shapes = [frame("a", 2, &image("Pictures/a.png")), frame("broken", 6, &image("Pictures/gone.png")), frame("b", 9, "<draw:text-box/>")];
    let o = open_bytes(drawing(&shapes, &[("Pictures/a.png", &png[..])]).bytes());
    let copy = saved(&copied(&o, &o.doc, "a", "copy"), &o);
    assert_eq!(pictures_of(&copy.bytes), ["Pictures/a.png"]);
    assert!(frame_of(&part(&copy.bytes, "content.xml"), "copy").contains("\"Pictures/a.png\""));
    // The first deleted: the copy names the entry still.
    let alone = saved(&without(&copy.doc, &["a"]), &copy);
    assert_eq!(part_bytes(&alone.bytes, "Pictures/a.png"), png);
    // Both deleted, and undone.
    let gone = saved(&without(&copy.doc, &["a", "copy"]), &alone);
    assert!(pictures_of(&gone.bytes).is_empty());
    let back = saved(&o.doc, &gone);
    assert_eq!(pictures_of(&back.bytes), ["Pictures/a.png"]);
    assert_eq!(shown(named(&open_bytes(back.bytes).doc, "a")).map(|(bytes, _)| bytes), Some(png));
}

/// A picture that the file stores because deflate shrinks it past the ratio a package may have: a copy is stored too.
#[test]
fn a_copy_of_a_picture_that_deflates_past_the_ratio_is_stored() {
    let mut zeros = b"BM".to_vec();
    zeros.resize(3_000_000, 0);
    let mut w = diacraft_container::zip::ArchiveWriter::new();
    let stored = diacraft_container::zip::Method::Stored;
    let mut files = drawing(&[frame("a", 2, &image("Pictures/a.bmp"))], &[("Pictures/a.bmp", &zeros[..])]).files();
    let rows: Vec<(String, &str)> =
        files.iter().map(|(name, _)| (name.clone(), if name.ends_with(".bmp") { "image/bmp" } else { "text/xml" })).collect();
    let rows: Vec<(&str, &str)> = rows.iter().map(|(name, media)| (name.as_str(), *media)).collect();
    files.push(("META-INF/manifest.xml".to_owned(), manifest(DRAWING, &rows).into_bytes()));
    w.add("mimetype", DRAWING.as_bytes(), stored).unwrap();
    for (name, bytes) in &files {
        w.add(name, bytes, stored).unwrap();
    }
    let o = open_bytes(w.finish().unwrap());
    let copy = saved(&copied(&o, &o.doc, "a", "copy"), &o);
    assert_eq!(pictures_of(&copy.bytes), ["Pictures/a.bmp", "Pictures/image1.bmp"]);
    assert_eq!(part_bytes(&copy.bytes, "Pictures/image1.bmp"), zeros);
}
