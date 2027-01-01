//! **A Save after an Undo that went back over a save across** (`docs/architecture.md`, "A save beside its session"): Undo brings back a drawing in the form of the file it was in then, and the Save
//! writes it whole into the file it stands on now. Every drawing here is made by code, as another program's `.odg`.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::draw::shown_text_view;
use serde_json::json;

use crate::io::across::across::png;
use crate::io::formats::odgfile::odg_cross_fontname::with_entry;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, frame_of, id_of, names_of, open_bytes_in, part_bytes, part_names, part_of, rect, same_frame};

/// The files that the Saves As write, one after the other.
const CHAINS: [&[&str]; 7] = [
    &["vsdx", "odg"],
    &["vsdx", "odg", "odg"],
    &["vsdx", "diacraft", "odg"],
    &["diacraft", "vsdx", "odg"],
    &["vsdx"],
    &["vsdx", "diacraft"],
    &["odg", "vsdx", "odg", "vsdx"],
];

/// What a person presses after them, before the last Save.
const WAYS: [&[&str]; 7] = [
    &["edit.undo"],
    &["edit.undo", "edit.undo"],
    &["edit.undo", "edit.redo"],
    &["edit.undo", "edit.redo", "edit.undo"],
    &["edit.undo", "file.save", "edit.redo"],
    &["edit.undo", "edit.undo", "file.save", "edit.redo", "file.save", "edit.redo"],
    &["edit.undo", "file.save", "edit.redo", "file.save", "edit.undo"],
];

const MASTER: &str = r#"<style:master-page style:name="Default" style:page-layout-name="PM1"/>"#;

/// Another program's drawing of `pages` pages with two boxes each and a picture on the first, whose first page has a box on its background when `on_a_background`, and an entry that nothing reads.
fn another_programs(pages: usize, on_a_background: bool) -> Vec<u8> {
    let mut drawing = Drawing::new().file("Pictures/p.png", &png(7)).file("Extra/keep.xml", b"<kept/>");
    for page in 0..pages {
        let picture = r#"<draw:frame draw:style-name="gr1" draw:layer="layout" draw:name="P" svg:width="4cm" svg:height="2cm" svg:x="8cm" svg:y="8cm"><draw:image xlink:href="Pictures/p.png" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"#;
        let boxes = format!("{}{}", rect("A", (2.0, 2.0, 4.0, 2.0), "one"), rect("B", (8.0, 2.0, 4.0, 2.0), "two"));
        drawing = drawing.page(&format!("{boxes}{}", if page == 0 { picture } else { "" }));
    }
    let bytes = drawing.bytes();
    if !on_a_background {
        return bytes;
    }
    let ground = rect("Z", (14.0, 2.0, 4.0, 2.0), "ground");
    let masters = format!(r#"{MASTER}<style:master-page style:name="Back" style:page-layout-name="PM1">{ground}</style:master-page>"#);
    let content = part_of(&bytes, "content.xml").replacen(r#"draw:master-page-name="Default""#, r#"draw:master-page-name="Back""#, 1);
    let bytes = with_entry(&bytes, "content.xml", content.as_bytes());
    with_entry(&bytes, "styles.xml", part_of(&bytes, "styles.xml").replace(MASTER, &masters).as_bytes())
}

/// The drawing opened and the box `A` of its first page moved twice, a step each.
fn moved_twice(dir: &Dir, bytes: &[u8]) -> Session {
    let mut s = open_bytes_in(dir, "a.odg", bytes);
    let a = id_of(s.document().unwrap(), 0, "A");
    for (dx, dy) in [(0.25, 0.0), (0.0, 0.5)] {
        run(&mut s, "shape.move", json!({ "ids": [a], "dx": dx, "dy": dy }));
    }
    s
}

/// Saves the drawing as `chain` says → the name of the last file.
fn save_along(s: &mut Session, dir: &Dir, chain: &[&str]) -> String {
    let mut last = String::new();
    for (at, extension) in chain.iter().enumerate() {
        last = format!("s{at}.{extension}");
        run(s, "file.save_as", json!({ "path": dir.path(&last) }));
    }
    last
}

/// The page with a box `A`, by its number in the list: a drawing read from a VSDX file has its background pages first, and one read from an `.odg` last.
fn first_page(doc: &Document) -> usize {
    (0..doc.pages.len()).find(|&page| names_of(doc, page).iter().any(|name| name == "A")).expect("a page with a box A")
}

/// Asserts that the file `name` opens as the drawing of the session: its pages, and on each the shapes in order and where they stand.
#[track_caller]
fn assert_the_file_holds(s: &Session, dir: &Dir, name: &str, what: &str) {
    let again = open_bytes_in(dir, &format!("again-{name}"), &dir.read(name));
    let (drawing, file) = (s.document().unwrap(), again.document().unwrap());
    let pages = |doc: &Document| {
        let mut pages: Vec<_> = doc.pages.iter().enumerate().map(|(at, page)| (page.background, page.name.to_string(), at)).collect();
        pages.sort();
        pages
    };
    let (drawn, read) = (pages(drawing), pages(file));
    assert_eq!(drawn.len(), read.len(), "{what}: the pages");
    for ((background, page, at), (is_background, named, there)) in drawn.into_iter().zip(read) {
        assert_eq!((background, &page), (is_background, &named), "{what}: the pages");
        assert_eq!(names_of(drawing, at), names_of(file, there), "{what}: the shapes of {page}");
        for shape in names_of(drawing, at) {
            same_frame(frame_of(drawing, at, &shape), frame_of(file, there, &shape), &format!("{what}: {shape} of {page}"));
        }
    }
}

/// The words of the shape `name` of the page with the box `A`.
fn words_of(doc: &Document, name: &str) -> String {
    shown_text_view(doc, doc.pages.get(first_page(doc)).unwrap().id, id_of(doc, first_page(doc), name)).unwrap().chars
}

/// A person who only pressed Undo and Redo gets the Save, and the file holds the drawing that they see.
#[test]
fn a_drawing_undone_over_a_save_across_is_saved() {
    for (pages, on_a_background) in [(2, false), (1, true)] {
        let bytes = another_programs(pages, on_a_background);
        for chain in CHAINS {
            for way in WAYS {
                let dir = Dir::new();
                let mut s = moved_twice(&dir, &bytes);
                let last = save_along(&mut s, &dir, chain);
                let what = format!("{pages} pages, background {on_a_background}, {chain:?}, {way:?}");
                for step in way.iter().chain(&["file.save"]) {
                    s.execute(step, &json!({})).unwrap_or_else(|why| panic!("{what}: {step}: {why}"));
                }
                assert!(!s.is_dirty(), "{what}");
                assert_the_file_holds(&s, &dir, &last, &what);
            }
        }
    }
}

/// An edit after the Undo is saved with it.
#[test]
fn an_edit_after_such_an_undo_is_saved() {
    for chain in CHAINS {
        let dir = Dir::new();
        let mut s = moved_twice(&dir, &another_programs(2, true));
        let last = save_along(&mut s, &dir, chain);
        run(&mut s, "edit.undo", json!({}));
        let b = id_of(s.document().unwrap(), first_page(s.document().unwrap()), "B");
        run(&mut s, "shape.set_text", json!({ "id": b, "text": "other words" }));
        run(&mut s, "file.save", json!({}));
        assert_the_file_holds(&s, &dir, &last, &format!("{chain:?}"));
        let again = open_bytes_in(&dir, &format!("words-{last}"), &dir.read(&last));
        let (drawing, file) = (s.document().unwrap(), again.document().unwrap());
        assert_eq!((words_of(drawing, "B"), words_of(file, "B")), ("other words".to_owned(), "other words".to_owned()), "{chain:?}");
    }
}

/// The Save after the Undo keeps the picture and the entry that nothing reads.
#[test]
fn the_picture_and_the_unknown_entry_stay_when_an_undone_drawing_is_saved() {
    for way in WAYS {
        let dir = Dir::new();
        let mut s = moved_twice(&dir, &another_programs(1, false));
        let last = save_along(&mut s, &dir, &["vsdx", "odg"]);
        for step in way.iter().chain(&["file.save"]) {
            run(&mut s, step, json!({}));
        }
        let file = dir.read(&last);
        assert!(part_names(&file).iter().any(|name| part_bytes(&file, name).as_deref() == Some(&png(7))), "{way:?}: the picture");
        assert_eq!(part_bytes(&file, "Extra/keep.xml").as_deref(), Some(b"<kept/>".as_slice()), "{way:?}");
    }
}
