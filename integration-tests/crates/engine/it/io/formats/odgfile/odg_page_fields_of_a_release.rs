//! **A field of a page's number or of the count of the pages that an earlier release read as the words `<number>` or `<count>` is saved in an `.odg` with the number**, as every program shows it. The words are a
//! placeholder that LibreOffice writes into the field; 0.3.0 took them for what the field shows, and its VSDX and `.diacraft` files hold them.
//!
//! The files are 0.3.0's, made by that program from `page-number.fodg`, one field on one page, from `page-fields.fodg`, three pages with a master page that has fields of its own, and from the steps in
//! `page-number-of-a-master-steps.jsonl`.

use diacraft_doc::{Document, ShapeList, TextPart};
use diacraft_engine::{Session, check};
use serde_json::json;

use super::odg_from_vsdx::Trip;
use super::odg_saved_by_a_release::{Saved, saved_whole};
use crate::run;
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::{content_of, part_of, read_back, without_ours};

/// One text box with the page's number.
const ONE_PAGE: Saved = &[("a.diacraft", include_bytes!("odg_saved_by_a_release/page-number-saved-by-0.3.0.diacraft"))];
/// Fields before other words and after them, in links and in a group, a field with other words, and the typed words `<number>`.
const THREE_PAGES: Saved = &[("a.diacraft", include_bytes!("odg_saved_by_a_release/page-fields-saved-by-0.3.0.diacraft"))];

/// A shape that shows the text of its master, the shape of [`ONE_PAGE`].
const OF_A_MASTER: Saved = &[("a.diacraft", include_bytes!("odg_saved_by_a_release/page-number-of-a-master-saved-by-0.3.0.diacraft"))];

/// What the shapes of [`THREE_PAGES`] show in the `.odg`, each after the number of its page.
const NUMBERS: [&str; 7] = [
    "1 of: Sheet 1 of 3, in a book",
    "2 number: 2",
    "2 other: ii",
    "2 typed: <number>",
    "2 member: First line\n2",
    "3 count: 3",
    "background footer: <number>/<count>",
];

/// The words that each shape with a text shows, with its page and its name.
fn words(doc: &Document) -> Vec<String> {
    fn of(page: &str, shapes: &ShapeList, found: &mut Vec<String>) {
        for shape in shapes.iter() {
            if let Some(text) = &shape.text {
                let shown =
                    text.parts.iter().map(|part| if let TextPart::Chars(shown) | TextPart::Fld { text: shown, .. } = part { shown } else { "" });
                found.push(format!("{page} {}: {}", shape.name.as_deref().unwrap_or_default(), shown.collect::<String>()));
            }
            of(page, &shape.children, found);
        }
    }
    let mut found = Vec::new();
    let mut number = 0;
    for page in doc.pages.iter().filter(|page| !page.background) {
        number += 1;
        of(&number.to_string(), &page.shapes, &mut found);
    }
    for page in doc.pages.iter().filter(|page| page.background) {
        of("background", &page.shapes, &mut found);
    }
    found
}

/// Every cell of every shape but those of the `Field` rows, and what each connector is glued to.
fn all_but_the_fields(doc: &Document) -> String {
    fn of(shapes: &ShapeList, found: &mut String) {
        for shape in shapes.iter() {
            let sections: Vec<_> = shape.sheet.sections.iter().filter(|section| section.name.as_str() != "Field").collect();
            *found += &format!("{} {:?} {:?} {:?}\n", shape.id, shape.name, shape.sheet.cells, sections);
            of(&shape.children, found);
        }
    }
    let mut found = String::new();
    for page in doc.pages.iter() {
        of(&page.shapes, &mut found);
        found += &format!("{:?}\n", page.connects);
    }
    found
}

/// Opens `bytes` and saves the drawing as an `.odg`, whose check finds nothing: the session after the save.
#[track_caller]
fn saved_as_odg(dir: &Dir, name: &str, bytes: &[u8]) -> Session {
    let mut s = opened(&dir.write(name, bytes));
    saved_whole(&mut s, dir, name);
    s
}

/// One page and three: each field on a page shows the number in the file and in the window, and one of the master page, one with other words and the typed words stay as they are.
#[test]
fn the_page_fields_of_an_earlier_release_are_saved_with_the_number() {
    for (drawing, was, is) in
        [(ONE_PAGE, "1 number: <number>", vec!["1 number: 1"]), (THREE_PAGES, "1 of: Sheet <number> of <count>, in a book", NUMBERS.to_vec())]
    {
        for &(name, bytes) in drawing {
            let dir = Dir::new();
            assert_eq!(words(opened(&dir.write(name, bytes)).document().unwrap())[0], was, "{name}: the premise");
            let s = saved_as_odg(&dir, name, bytes);
            assert_eq!(words(s.document().unwrap()), is, "{name}: in the window after the save");
            assert_eq!(words(opened(&dir.path("saved.odg")).document().unwrap()), is, "{name}: in the file");
            assert_eq!(words(&read_back(&without_ours(&dir.read("saved.odg"))).0), is, "{name}: in a program that knows nothing of DiaCraft's data");
        }
    }
}

/// The file says the number in the element of the field, with the attributes, the link and the span that were round the placeholder. The master page keeps its placeholder, which each page shows as its own number.
#[test]
fn the_field_keeps_its_element_and_what_stands_round_it() {
    for &(name, bytes) in THREE_PAGES {
        let dir = Dir::new();
        saved_as_odg(&dir, name, bytes);
        let (content, styles) = (content_of(&dir.read("saved.odg")), part_of(&dir.read("saved.odg"), "styles.xml"));
        for said in [
            r#"<text:a xlink:type="simple" xlink:href="https://example.com/"><text:page-number>1</text:page-number></text:a>"#,
            r#"<text:span text:class-names="pages"><text:page-count>3</text:page-count></text:span>, in <text:a "#,
            r#"xlink:href="https://example.com/book">a book</text:a>"#,
            r#"<text:page-number style:num-format="i">ii</text:page-number>"#,
            r#"<text:page-number text:select-page="current">2</text:page-number>"#,
            r#"<text:p>&lt;number&gt;</text:p>"#,
        ] {
            assert!(content.contains(said), "{name}, {said}: {content}");
        }
        for said in ["<text:page-number>&lt;number&gt;</text:page-number>", "<text:page-count>&lt;count&gt;</text:page-count>"] {
            assert!(styles.contains(said), "{name}, {said}: {styles}");
        }
    }
}

/// Nothing else of the drawing changes: every other cell and the glue are as they were, in the window and in the file.
#[test]
fn no_other_cell_and_no_glue_changes() {
    for (name, bytes) in [ONE_PAGE, THREE_PAGES].concat() {
        let dir = Dir::new();
        let before = all_but_the_fields(opened(&dir.write(name, bytes)).document().unwrap());
        let s = saved_as_odg(&dir, name, bytes);
        assert_eq!(all_but_the_fields(s.document().unwrap()), before, "{name}: in the window");
        let content = content_of(&dir.read("saved.odg"));
        let glue = r#"draw:start-shape="of" draw:start-glue-point="2" draw:end-shape="rect" draw:end-glue-point="0""#;
        assert_eq!(content.contains(glue), content.contains("<draw:connector"), "{name}: {content}");
    }
}

/// The second save: with no change it leaves the bytes of the file, in the same window and in another, and after a shape was moved it holds the drawing.
#[test]
fn the_saved_drawing_is_saved_again() {
    for (name, bytes) in [ONE_PAGE, THREE_PAGES].concat() {
        let trip = Trip::try_of_file(name, bytes).unwrap_or_else(|words| panic!("{name}: {words}"));
        assert_eq!(trip.classes(), Vec::<String>::new(), "{name}: {}", trip.said["checked"]);
        // The last page, whose shape no connector is glued to.
        let page = trip.before.pages.iter().rfind(|page| !page.background).unwrap();
        let moved = json!({ "page": page.id, "ids": [page.shapes.get(0).unwrap().id], "dx": 0.5, "dy": 0.25 });
        trip.holds_after("shape.move", moved.clone());
        let dir = Dir::new();
        let mut s = saved_as_odg(&dir, name, bytes);
        let first = dir.read("saved.odg");
        let mut other = opened(&dir.write("other.odg", &first));
        for (window, file) in [(&mut s, "saved.odg"), (&mut other, "other.odg")] {
            run(window, "file.save", json!({}));
            assert!(dir.read(file) == first, "{name}: a save with no change leaves {file} as it is");
        }
        run(&mut s, "shape.move", moved);
        let said = run(&mut s, "file.save", json!({}));
        assert_eq!(said["checked"]["classes"], json!([]), "{name}: {said}");
        let again = opened(&dir.path("saved.odg"));
        assert_eq!(check::explain_odg(s.document().unwrap(), again.document().unwrap()), Vec::<String>::new(), "{name}");
    }
}

/// The version from before the save, which Undo brings back, holds the placeholder: it is written with the number too.
#[test]
fn a_version_from_before_the_save_is_saved_with_the_number() {
    for &(name, bytes) in THREE_PAGES {
        let dir = Dir::new();
        let mut s = opened(&dir.write(name, bytes));
        let page = s.document().unwrap().pages.iter().find(|page| !page.background).unwrap().id;
        run(&mut s, "shape.set_text", json!({ "page": page, "id": 2, "text": "A box" }));
        saved_whole(&mut s, &dir, name);
        run(&mut s, "edit.undo", json!({}));
        assert!(words(s.document().unwrap())[0].contains("<number>"), "{name}: the premise: {:?}", words(s.document().unwrap()));
        let said = run(&mut s, "file.save", json!({}));
        assert_eq!(said["checked"]["classes"], json!([]), "{name}: {said}");
        assert_eq!(words(opened(&dir.path("saved.odg")).document().unwrap()), NUMBERS, "{name}");
    }
}

/// A shape that shows the text of its master is saved with the number of its own page: the drawing gives its row the value, and its master keeps the placeholder.
#[test]
fn a_shape_that_shows_the_text_of_its_master_is_saved_with_the_number() {
    for &(name, bytes) in OF_A_MASTER {
        let dir = Dir::new();
        let before = opened(&dir.write(name, bytes));
        assert!(before.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().text.is_none(), "{name}: the premise");
        let s = saved_as_odg(&dir, name, bytes);
        assert_eq!(s.document().unwrap().masters, before.document().unwrap().masters, "{name}");
        assert_eq!(words(opened(&dir.path("saved.odg")).document().unwrap()), ["1 Numbered: 1"], "{name}: in the file");
        assert_eq!(
            words(&read_back(&without_ours(&dir.read("saved.odg"))).0),
            ["1 Numbered: 1"],
            "{name}: in a program that knows nothing of DiaCraft's data"
        );
    }
}

/// An `.odg` with the placeholder keeps its bytes when it is saved with no change, and the placeholder of a field that nobody touched when it is saved after an edit.
#[test]
fn an_odg_with_the_placeholder_is_left_as_it_is() {
    let trip = Trip::try_of_file(THREE_PAGES[0].0, THREE_PAGES[0].1).unwrap();
    let placeholder = "<text:page-number>&lt;number&gt;</text:page-number>";
    let content = content_of(&trip.bytes()).replace("<text:page-number>1</text:page-number>", placeholder);
    let bytes = trip.package_with("content.xml", content);
    let dir = Dir::new();
    let mut s = opened(&dir.write("a.odg", &bytes));
    assert_eq!(words(s.document().unwrap()), NUMBERS, "the premise");
    run(&mut s, "file.save", json!({}));
    assert!(dir.read("a.odg") == bytes, "a save with no change leaves the file as it is");
    let page = s.document().unwrap().pages.iter().find(|page| !page.background).unwrap().id;
    run(&mut s, "shape.move", json!({ "page": page, "ids": [2], "dx": 0.5, "dy": 0.25 }));
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!(said["checked"]["classes"], json!([]), "{said}");
    assert!(content_of(&dir.read("a.odg")).contains(placeholder), "{}", content_of(&dir.read("a.odg")));
}
