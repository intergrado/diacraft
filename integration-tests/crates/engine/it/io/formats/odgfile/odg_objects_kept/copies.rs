//! What a duplicate, a page copy, a paste and an undo make of an embedded object or a picture of the file, through the commands: each save writes it whole,
//! a second save is no edit, and no file of another type made after it holds a part that nothing shows.

use diacraft_engine::Session;
use diacraft_testkit::package::{OD, PageSpec, Pkg, VsdxBuilder};

use super::*;
use crate::io::across::across::compound;
use crate::support::odg_build::{content_of, part_names, read_back};

const CONTENT: &[u8] = b"<office:document-content/>";

/// The metafile of LibreOffice's own that stands for its objects, which DiaCraft does not draw.
const SVM: &[u8] = b"VCLMTF\x01\x00 a metafile";

/// The rectangle `A` and the object `O`, whose picture is a metafile of LibreOffice's own, as LibreOffice writes a chart or a formula.
fn chart() -> Vec<u8> {
    let shapes = [rect("A", (2.0, 3.0, 4.0, 2.0), ""), object_frame("O", &embedded())].concat();
    package_of(&shapes, &object_parts(SVM.to_vec(), "application/x-openoffice-gdimetafile"))
}

/// The numbers of the objects whose folder or file the package has, those that a frame names, and those that have a row of their own, in order, one that is named twice twice.
fn objects(bytes: &[u8]) -> [Vec<u32>; 3] {
    let number = |name: &str| -> Option<u32> { name.strip_prefix("Object ")?.split('/').next()?.parse().ok() };
    let quoted = |text: &str, before: &str| -> Vec<String> {
        text.split(before).skip(1).filter_map(|rest| rest.split('"').next()).map(|name| name.trim_start_matches("./").to_owned()).collect()
    };
    let mut held: Vec<u32> = part_names(bytes).iter().filter_map(|name| number(name)).collect();
    held.sort_unstable();
    held.dedup();
    let markup = content_of(bytes) + &part_of(bytes, "styles.xml");
    let mut named: Vec<u32> = quoted(&markup, "xlink:href=\"").iter().filter_map(|name| number(name)).collect();
    named.sort_unstable();
    let folders = quoted(&part_of(bytes, "META-INF/manifest.xml"), "manifest:full-path=\"");
    let mut rows: Vec<u32> = folders.iter().filter(|name| name.ends_with('/') || !name.contains('/')).filter_map(|name| number(name)).collect();
    rows.sort_unstable();
    [held, named, rows]
}

/// The package holds the objects of `numbers` and no other, each named by one frame and by one row.
#[track_caller]
fn assert_objects(bytes: &[u8], numbers: &[u32], what: &str) {
    assert_eq!(objects(bytes), [numbers.to_vec(), numbers.to_vec(), numbers.to_vec()], "{what}");
}

fn undo(s: &mut Session) {
    run(s, "edit.undo", json!({}));
}

/// `file.save`, whose check names nothing, twice: the second is no edit.
#[track_caller]
fn saved_twice(dir: &Dir, s: &mut Session, what: &str) -> Vec<u8> {
    assert_eq!(save(s)["edited"], true, "{what}");
    let bytes = dir.read("a.odg");
    assert_eq!(save(s)["edited"], false, "{what}: a second save is no edit");
    assert_eq!(dir.read("a.odg"), bytes, "{what}");
    bytes
}

#[track_caller]
fn save_as(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    run(s, "file.save_as", json!({ "path": dir.path(name) }));
    dir.read(name)
}

/// A page with a chart is duplicated: the copy has a chart of its own, in the file, in the file opened again, and in files of other types made of either.
#[test]
fn a_duplicated_page_has_an_object_of_its_own() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &chart());
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    run(&mut s, "page.duplicate", json!({ "id": page }));
    let bytes = saved_twice(&dir, &mut s, "the page and its copy");
    assert_objects(&bytes, &[1, 2], "the page and its copy");
    let (doc, _) = read_back(&bytes);
    for page in doc.pages.iter() {
        let shape = page.shapes.iter().find(|shape| shape.name_u.as_deref() == Some("O")).unwrap();
        assert_eq!(&*shape.foreign.as_ref().unwrap().picture.as_ref().unwrap().bytes, SVM);
    }
    // The page the copy was made of is deleted, and the file of another type holds the copy's object alone.
    run(&mut s, "page.delete", json!({ "id": page }));
    assert_objects(&saved_twice(&dir, &mut s, "the copy alone"), &[2], "the copy alone");
    save_as(&mut s, &dir, "b.diacraft");
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path("b.diacraft") }));
    let new = save_as(&mut again, &dir, "c.odg");
    let [held, named, rows] = objects(&new);
    assert_eq!((held.len(), &named, &rows), (1, &held, &held), "one object, named by its frame and its row");
}

/// Other programs name a picture for an object and write none: a duplicate is saved, into the file and into a whole new one, and each frame names the picture as it did.
#[test]
fn a_copy_of_an_object_whose_picture_the_file_names_and_lacks_is_saved() {
    let dir = Dir::new();
    let mut parts = object_parts(Vec::new(), "");
    parts.retain(|(name, _, _)| name.starts_with("Object 1/"));
    let mut s = open_bytes_in(&dir, "a.odg", &package_of(&object_frame("O", &embedded()), &parts));
    let o = id_of(s.document().unwrap(), 0, "O");
    run(&mut s, "shape.duplicate", json!({ "ids": [o] }));
    let into_the_file = saved_twice(&dir, &mut s, "copied");
    save_as(&mut s, &dir, "b.diacraft");
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path("b.diacraft") }));
    let whole = save_as(&mut again, &dir, "c.odg");
    for (bytes, what) in [(&into_the_file, "into the file"), (&whole, "a whole new file")] {
        assert_objects(bytes, &[1, 2], what);
        assert_eq!(content_of(bytes).matches("\"./ObjectReplacements/Object 1\"").count(), 2, "{what}");
    }
}

/// A copy that a save wrote is known in the drawing by the names of the object it was made of. No file made later holds the entries of the copy with nothing to show them.
#[test]
fn a_file_of_another_type_made_after_a_copy_was_saved_holds_no_part_that_nothing_shows() {
    for deleted in [None, Some("O")] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &chart());
        let o = id_of(s.document().unwrap(), 0, "O");
        run(&mut s, "shape.duplicate", json!({ "ids": [o] }));
        save(&mut s);
        if deleted.is_some() {
            run(&mut s, "shape.delete", json!({ "ids": [o] }));
        }
        save_as(&mut s, &dir, "b.diacraft");
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": dir.path("b.diacraft") }));
        assert_eq!(again.document().unwrap().parts.iter().filter(|part| part.name.starts_with("Object ")).count(), 1, "the object is held once");
        let new = save_as(&mut again, &dir, "c.odg");
        let numbers: Vec<u32> = if deleted.is_some() { vec![1] } else { vec![1, 2] };
        assert_objects(&new, &numbers, &format!("deleted: {deleted:?}"));
    }
}

/// A duplicate, its delete and an undo, each with a save after it; and a duplicate of the duplicate in the file opened again.
#[test]
fn a_copy_that_was_deleted_and_undone_after_a_save_is_whole_again() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &chart());
    let o = id_of(s.document().unwrap(), 0, "O");
    run(&mut s, "shape.duplicate", json!({ "ids": [o] }));
    let copy = last(s.document().unwrap()).id;
    assert_objects(&saved_twice(&dir, &mut s, "copied"), &[1, 2], "copied");
    run(&mut s, "shape.delete", json!({ "ids": [copy] }));
    assert_objects(&saved_twice(&dir, &mut s, "deleted"), &[1], "deleted");
    undo(&mut s);
    assert_objects(&saved_twice(&dir, &mut s, "undone"), &[1, 2], "undone");
    let bytes = dir.read("a.odg");
    assert_eq!(part_bytes(&bytes, "Object 2/content.xml").as_deref(), Some(CONTENT));

    let mut s = open_bytes_in(&dir, "a.odg", &bytes);
    let copy = last(s.document().unwrap()).id;
    run(&mut s, "shape.duplicate", json!({ "ids": [copy] }));
    assert_objects(&saved_twice(&dir, &mut s, "a copy of the copy"), &[1, 2, 3], "a copy of the copy");
}

/// Words typed on an object of the file and on a copy, a flip of either and an undo of each: the object stays in the file, once.
#[test]
fn words_and_flips_on_an_object_are_saved_and_undone() {
    for copied in [false, true] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &chart());
        let mut id = id_of(s.document().unwrap(), 0, "O");
        let numbers: &[u32] = if copied { &[1, 2] } else { &[1] };
        if copied {
            run(&mut s, "shape.duplicate", json!({ "ids": [id] }));
            id = last(s.document().unwrap()).id;
        }
        run(&mut s, "shape.flip", json!({ "ids": [id], "axis": "horizontal" }));
        let bytes = saved_twice(&dir, &mut s, "flipped");
        assert_objects(&bytes, numbers, "flipped");
        let flipped = |doc: &Document| {
            doc.pages
                .get(0)
                .unwrap()
                .shapes
                .iter()
                .filter(|s| s.sheet.cell("FlipX").is_some_and(|c| c.value.as_ref().unwrap().number() == Some(1.0)))
                .count()
        };
        assert_eq!(flipped(&read_back(&bytes).0), 1, "copied: {copied}");
        run(&mut s, "shape.set_text", json!({ "id": id, "text": "The third quarter" }));
        assert_eq!(save_loose(&mut s)["edited"], true);
        let bytes = dir.read("a.odg");
        assert_eq!(save_loose(&mut s)["edited"], false, "copied: {copied}");
        let held = objects(&bytes);
        assert_eq!((held[0].len(), &held[1], &held[2]), (numbers.len(), &held[0], &held[0]), "copied: {copied}");
        let words = |doc: &Document| {
            doc.pages
                .get(0)
                .unwrap()
                .shapes
                .iter()
                .filter(|s| s.text.as_ref().is_some_and(|t| format!("{t:?}").contains("The third quarter")))
                .count()
        };
        assert_eq!((words(&read_back(&bytes).0), flipped(&read_back(&bytes).0)), (1, 1), "copied: {copied}");
        undo(&mut s);
        undo(&mut s);
        save(&mut s);
        let (doc, _) = read_back(&dir.read("a.odg"));
        assert_eq!((words(&doc), flipped(&doc)), (0, 0), "copied: {copied}");
    }
}

/// A picture in LibreOffice's own metafile, which DiaCraft shows as a box: a duplicate and a page copy go into the file.
#[test]
fn a_copy_of_a_picture_that_is_not_drawn_is_saved() {
    let shapes = [rect("A", (2.0, 3.0, 4.0, 2.0), ""), picture_frame("P", "Pictures/p.svm", 12.0)].concat();
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &package_of(&shapes, &[("Pictures/p.svm", SVM.to_vec(), "image/x-vclgraphic")]));
    let p = id_of(s.document().unwrap(), 0, "P");
    run(&mut s, "shape.duplicate", json!({ "ids": [p] }));
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    run(&mut s, "page.duplicate", json!({ "id": page }));
    let bytes = saved_twice(&dir, &mut s, "copied");
    let pictures: Vec<String> = entries(&bytes).into_iter().filter(|name| name.starts_with("Pictures/")).collect();
    assert!(pictures.iter().all(|name| name.ends_with(".svm") && part_bytes(&bytes, name).as_deref() == Some(SVM)), "{pictures:?}");
    assert_eq!(content_of(&bytes).matches(".svm\"").count(), 4, "each frame names a picture");
}

/// A page with an object is made a background page: the master page of the file holds the frame with its object.
#[test]
fn an_object_on_a_page_that_is_made_a_background_page_stays_whole() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &chart());
    run(&mut s, "page.add", json!({ "name": "Two" }));
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    run(&mut s, "page.type", json!({ "page": page, "type": "background" }));
    assert_eq!(save_loose(&mut s)["edited"], true);
    let bytes = dir.read("a.odg");
    assert_objects(&bytes, &[1], "a background page");
    assert!(part_of(&bytes, "styles.xml").contains("<draw:object "), "the frame is the master page's");
    assert_eq!(save_loose(&mut s)["edited"], false, "a second save is no edit");
    let shown = |doc: &Document| {
        let shapes = doc.pages.iter().flat_map(|page| page.shapes.iter());
        shapes.filter_map(|shape| shape.foreign.as_ref()?.picture.as_ref()).map(|picture| picture.bytes.to_vec()).collect::<Vec<_>>()
    };
    assert_eq!(shown(&read_back(&bytes).0), [SVM], "the picture that stands for it is there after the reopen");

    // In a whole new file.
    save_as(&mut s, &dir, "b.diacraft");
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path("b.diacraft") }));
    let whole = save_as(&mut again, &dir, "c.odg");
    assert_objects(&whole, &[1], "a whole new file");
    assert_eq!(shown(&read_back(&whole).0), [SVM]);

    // In the file opened again, a copy on the background page that the file has, and an undo of it.
    let mut s = open_bytes_in(&dir, "a.odg", &bytes);
    let background = s.document().unwrap().pages.iter().find(|page| page.background).unwrap();
    let (page, o) = (background.id, background.shapes.iter().find(|shape| shape.foreign.is_some()).unwrap().id);
    run(&mut s, "shape.duplicate", json!({ "ids": [o], "page": page }));
    save_loose(&mut s);
    assert_objects(&dir.read("a.odg"), &[1, 2], "a copy on the background page");
    undo(&mut s);
    save_loose(&mut s);
    assert_objects(&dir.read("a.odg"), &[1], "undone");

    // And a page of the drawing's own again.
    run(&mut s, "page.type", json!({ "page": page, "type": "foreground" }));
    assert_eq!(save_loose(&mut s)["edited"], true);
    let bytes = dir.read("a.odg");
    assert_objects(&bytes, &[1], "a page of the drawing again");
    assert!(content_of(&bytes).contains("<draw:object "), "the frame is the page's");
    assert_eq!(shown(&read_back(&bytes).0), [SVM]);
}

/// Two pages of two sizes over one background page with an object and a copy of it: the file has a master page for each size, whose frames name the same objects, each in the package once. A deleted
/// object leaves both and the package.
#[test]
fn an_object_on_the_background_of_pages_of_two_sizes_is_in_the_package_once() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &chart());
    run(&mut s, "page.add", json!({ "name": "Two" }));
    run(&mut s, "page.add", json!({ "name": "Three" }));
    let ids: Vec<u32> = s.document().unwrap().pages.iter().map(|page| page.id).collect();
    let [back, two, three] = ids[..] else { panic!("{ids:?}") };
    let o = id_of(s.document().unwrap(), 0, "O");
    run(&mut s, "shape.duplicate", json!({ "ids": [o], "page": back }));
    let copy = last(s.document().unwrap()).id;
    run(&mut s, "page.type", json!({ "page": back, "type": "background" }));
    run(&mut s, "page.size", json!({ "page": three, "width": 20, "height": 7.5 }));
    for page in [two, three] {
        run(&mut s, "page.background", json!({ "page": page, "background": back }));
    }
    let in_the_package = |bytes: &[u8], numbers: &[u32], what: &str| {
        let [held, mut named, rows] = objects(bytes);
        assert_eq!(named.len(), 2 * numbers.len(), "{what}: a frame for each on the two master pages: {named:?}");
        named.dedup();
        assert_eq!((held, named, rows), (numbers.to_vec(), numbers.to_vec(), numbers.to_vec()), "{what}");
    };
    save_loose(&mut s);
    in_the_package(&dir.read("a.odg"), &[1, 2], "the background page");
    assert_eq!(save_loose(&mut s)["edited"], false, "a second save is no edit");
    run(&mut s, "shape.delete", json!({ "ids": [copy], "page": back }));
    save_loose(&mut s);
    in_the_package(&dir.read("a.odg"), &[1], "the copy deleted");
}

/// A drawing of a VSDX file with an OLE object, saved as an `.odg`: a duplicate made after it has its object in the file too, as it has in a file written whole.
#[test]
fn a_copy_of_the_object_of_a_vsdx_drawing_has_its_object_in_the_odg() {
    let object = r#"<Shape ID="5" Type="Foreign"><Cell N="PinX" V="3"/><Cell N="PinY" V="3"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><ForeignData ForeignType="Object" ObjectType="33280"><Rel r:id="rId1"/></ForeignData></Shape>"#;
    let part = "/visio/embeddings/oleObject1.bin";
    let parts = Pkg::new()
        .part(part, "application/vnd.openxmlformats-officedocument.oleObject", compound())
        .part("/visio/media/image1.png", "image/png", png())
        .rel(part, "rId1", &format!("{OD}image"), "../media/image1.png");
    let sheet = r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#;
    let page = PageSpec::new(1, "Page-1").sheet(sheet).shapes(object).rel("rId1", &format!("{OD}oleObject"), "../embeddings/oleObject1.bin");
    let dir = Dir::new();
    let path = dir.write("v.vsdx", &VsdxBuilder::new().page(page).with(parts).build());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    assert_objects(&save_as(&mut s, &dir, "a.odg"), &[1], "saved");
    run(&mut s, "shape.duplicate", json!({ "ids": [5] }));
    save_loose(&mut s);
    let bytes = dir.read("a.odg");
    assert_objects(&bytes, &[1, 2], "the copy");
    for name in ["Object 1", "Object 2"] {
        assert_eq!(part_bytes(&bytes, name), Some(compound()), "{name}");
    }
    assert_eq!(save_loose(&mut s)["edited"], false, "a second save is no edit");
    // And from the file opened again, whose object is the `.odg`'s own.
    let mut s = open_bytes_in(&dir, "a.odg", &bytes);
    let copy = last(s.document().unwrap()).id;
    run(&mut s, "shape.duplicate", json!({ "ids": [copy] }));
    assert_objects(&saved_twice(&dir, &mut s, "a copy of the copy"), &[1, 2, 3], "a copy of the copy");
}

/// An object of 50 MB copied twenty times: the drawing holds its bytes once, the `.odg`, which would hold them 21 times, is refused in words before one is compressed, and a `.diacraft` file takes it.
#[test]
fn twenty_copies_of_an_object_of_fifty_megabytes_are_refused_in_words_and_the_drawing_holds_the_bytes_once() {
    const LARGE: usize = 50 * 1024 * 1024;
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let noise = std::iter::repeat_with(|| {
        state = state.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(0x1405_7B7E_F767_814F);
        state.rotate_left(23).to_le_bytes()
    });
    let large: Vec<u8> = noise.take(LARGE / 8).flatten().collect();
    // (A type that the test's package stores and does not compress.)
    let parts: Vec<Part> = vec![("Object 1/content.xml", large, "image/none")];
    let bare = object_frame("O", &embedded()).replace(&format!("<draw:image xlink:href=\"./ObjectReplacements/Object 1\" {LINKS}/>"), "");
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &package_of(&bare, &parts));
    let before = dir.read("a.odg").len();
    let memory = s.held_memory().total();
    let o = id_of(s.document().unwrap(), 0, "O");
    for _ in 0..20 {
        run(&mut s, "shape.duplicate", json!({ "ids": [o] }));
    }
    let more = s.held_memory().total().saturating_sub(memory);
    assert!(more < LARGE as u64 / 4, "twenty copies and their undo steps take {more} bytes");
    let said = refused(&mut s);
    assert!(said.contains("larger than a save can take") || said.contains("more work or memory"), "{said}");
    assert_eq!(dir.read("a.odg").len(), before, "nothing was written");
    let native = save_as(&mut s, &dir, "b.diacraft");
    assert!(native.len() < LARGE + LARGE / 4, "the file holds the object once: {} bytes", native.len());
}
