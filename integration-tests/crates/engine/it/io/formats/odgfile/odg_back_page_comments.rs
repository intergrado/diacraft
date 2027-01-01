//! **A comment on a background page of an `.odg` is never lost without a word.** Such a page is a master page of the file, and no comment is read from one, so a save refuses it, whether the page is written for the first
//! time or is in the file already. The file stays as it is, the drawing keeps the comment, and another format takes it. Every input is built here.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_cross_fontname::with_entry;
use crate::run;
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::{DRAWING, Drawing, part_of};

/// The page that the drawings of these tests have as their background.
const BACK: u32 = 2;

/// What a person is told of a background page that an `.odg` cannot hold as it is.
const REFUSED: &str = "a background page was changed in a way this file cannot follow";

/// A command and what it is given.
type Call = (&'static str, Value);

/// A drawing of a page and its background page with a shape on each, saved as `name`, in the session that saved it or in one that opens the file.
fn with_a_background(dir: &Dir, design: bool, is_opened: bool) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    if design {
        run(&mut s, "page.design_background", json!({ "design": "brackish-lintel", "page": 1 }));
    } else {
        run(&mut s, "page.add", json!({ "background": true }));
        run(&mut s, "shape.draw", json!({ "page": BACK, "tool": "rectangle", "points": [[1, 1], [3, 2]] }));
        run(&mut s, "page.background", json!({ "page": 1, "background": BACK }));
    }
    assert!(s.document().unwrap().page(BACK).unwrap().background);
    run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[4, 4], [6, 5]] }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    if is_opened { opened(&dir.path("a.odg")) } else { s }
}

/// A file of another program whose master page holds a shape and an annotation, in a package or flat.
fn of_another_program(name: &str) -> Vec<u8> {
    let empty = r#"<style:master-page style:name="Default" style:page-layout-name="PM1"/>"#;
    let holds = r#"<style:master-page style:name="Default" style:page-layout-name="PM1"><draw:rect draw:name="back" svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"/><office:annotation svg:x="5cm" svg:y="2cm"><dc:creator>Ada</dc:creator><dc:date>2031-03-07T20:05:09</dc:date><text:p>Theirs</text:p></office:annotation></style:master-page>"#;
    let drawing = Drawing::new().page(r#"<draw:rect draw:name="box" svg:x="4cm" svg:y="4cm" svg:width="2cm" svg:height="1cm"/>"#);
    let in_it = |text: String| {
        assert!(text.contains(empty), "{text}");
        text.replace(empty, holds).into_bytes()
    };
    if name.ends_with(".fodg") { in_it(drawing.flat_xml(DRAWING)) } else { with_entry(&drawing.bytes(), "styles.xml", &in_it(drawing.styles_xml())) }
}

/// The background page of `s`, and a shape of it.
fn back_page(s: &Session) -> (u32, u32) {
    let page = s.document().unwrap().pages.iter().find(|page| page.background).unwrap();
    (page.id, page.shapes.iter().next().unwrap().id)
}

/// The text and the page of each comment.
fn comments_of(s: &mut Session) -> Vec<(u32, String)> {
    let listed = run(s, "comment.list", json!({}));
    let comments = listed["comments"].as_array().unwrap().iter();
    comments.map(|comment| (u32::try_from(comment["page"].as_u64().unwrap()).unwrap(), comment["text"].as_str().unwrap().to_owned())).collect()
}

/// The save of `name` is refused for its background page, and the file is `bytes` still.
fn is_refused(s: &mut Session, dir: &Dir, name: &str, bytes: &[u8], case: &str) {
    let words = s.execute("file.save", &json!({})).expect_err(case).to_string();
    assert!(words.contains(REFUSED), "{case}: {words}");
    assert!(dir.read(name) == bytes, "{case}: the file was written");
}

/// A comment on the page and one on its shape are refused, and so is what is made of them; with the comment gone, the drawing is saved.
#[test]
fn a_comment_on_a_background_page_of_the_file_is_refused_until_it_is_gone() {
    for (design, is_opened) in [(false, false), (false, true), (true, false), (true, true)] {
        for on_a_shape in [false, true] {
            let case = format!("design {design}, opened {is_opened}, on a shape {on_a_shape}");
            let dir = Dir::new();
            let mut s = with_a_background(&dir, design, is_opened);
            let bytes = dir.read("a.odg");
            let (page, shape) = back_page(&s);
            let mut params = json!({ "page": page, "text": "Bitte pruefen" });
            if on_a_shape {
                params["id"] = json!(shape);
            }
            let id = run(&mut s, "comment.add", params)["comment"]["id"].clone();
            is_refused(&mut s, &dir, "a.odg", &bytes, &format!("{case}, added"));
            run(&mut s, "comment.edit", json!({ "comment": id, "text": "Andere Worte" }));
            is_refused(&mut s, &dir, "a.odg", &bytes, &format!("{case}, changed"));
            // Another edit beside it changes nothing of that.
            run(&mut s, "shape.draw", json!({ "page": 1, "tool": "ellipse", "points": [[1, 5], [2, 6]] }));
            is_refused(&mut s, &dir, "a.odg", &bytes, &format!("{case}, beside another edit"));
            run(&mut s, "comment.delete", json!({ "comment": id }));
            let said = run(&mut s, "file.save", json!({}));
            assert_eq!(said["checked"]["classes"], json!([]), "{case}: {said}");
            let mut again = opened(&dir.path("a.odg"));
            assert_eq!(comments_of(&mut again), [], "{case}");
            assert_eq!(again.document().unwrap().page(1).unwrap().shapes.len(), 2, "{case}: the edit beside it");
        }
    }
}

/// What the refusal offers keeps the comment: a save as a file of another kind.
#[test]
fn the_comment_is_in_a_file_of_another_kind_after_the_refusal() {
    for name in ["b.diacraft", "b.vsdx"] {
        let dir = Dir::new();
        let mut s = with_a_background(&dir, true, true);
        let (bytes, (page, _)) = (dir.read("a.odg"), back_page(&s));
        run(&mut s, "comment.add", json!({ "page": page, "text": "Bitte pruefen" }));
        is_refused(&mut s, &dir, "a.odg", &bytes, name);
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        assert_eq!(comments_of(&mut opened(&dir.path(name))).iter().map(|(_, text)| text.as_str()).collect::<Vec<_>>(), ["Bitte pruefen"], "{name}");
    }
}

/// A comment on the page before the background page is in the file, and so is one that follows it.
#[test]
fn a_comment_on_a_page_beside_its_background_is_saved() {
    for (design, is_opened) in [(false, false), (false, true), (true, false), (true, true)] {
        let dir = Dir::new();
        let mut s = with_a_background(&dir, design, is_opened);
        for text in ["Eins", "Zwei"] {
            run(&mut s, "comment.add", json!({ "page": 1, "text": text }));
            let said = run(&mut s, "file.save", json!({}));
            assert_eq!(said["checked"]["classes"], json!([]), "{said}");
            let listed = comments_of(&mut s);
            assert!(listed.contains(&(1, text.to_owned())), "{listed:?}");
            assert_eq!(comments_of(&mut opened(&dir.path("a.odg"))), listed, "design {design}, opened {is_opened}");
        }
    }
}

/// The annotation that another program put on a master page is the file's: a save with no edit keeps the bytes, one after an edit of either page keeps the annotation, and a comment of ours on that page is refused.
#[test]
fn an_annotation_of_another_program_on_a_master_page_stays_in_the_file() {
    for name in ["a.odg", "a.fodg"] {
        let file = of_another_program(name);
        let theirs = |bytes: &[u8]| {
            let text = if name == "a.fodg" { String::from_utf8(bytes.to_vec()).unwrap() } else { part_of(bytes, "styles.xml") };
            text.matches("<text:p>Theirs</text:p></office:annotation></style:master-page>").count()
        };
        assert_eq!(theirs(&file), 1);
        let edits: [fn(u32, u32) -> Call; 2] = [
            |_, _| ("shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[5, 5], [7, 6]] })),
            |page, shape| ("shape.move", json!({ "page": page, "ids": [shape], "dx": 0.5, "dy": 0.0 })),
        ];
        for edit in edits {
            let dir = Dir::new();
            let mut s = opened(&dir.write(name, &file));
            run(&mut s, "file.save", json!({}));
            assert!(dir.read(name) == file, "{name}: nothing was edited");
            let (page, shape) = back_page(&s);
            let (command, params) = edit(page, shape);
            let case = format!("{name}, {command}");
            run(&mut s, command, params);
            let said = run(&mut s, "file.save", json!({}));
            assert_eq!(said["checked"]["classes"], json!([]), "{case}: {said}");
            let bytes = dir.read(name);
            assert!(bytes != file && theirs(&bytes) == 1, "{case}");
            run(&mut s, "comment.add", json!({ "page": page, "text": "Unsere" }));
            is_refused(&mut s, &dir, name, &bytes, &case);
            run(&mut s, "edit.undo", json!({}));
            run(&mut s, "file.save", json!({}));
            assert_eq!(theirs(&dir.read(name)), 1, "{case}: after the undo");
        }
    }
}
