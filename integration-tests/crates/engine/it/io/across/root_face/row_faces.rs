//! A VSDX file states the default face in each row of letters past the first, and the drawing that is opened from it does not hold it: the words of a text whose first row names no face have one
//! face in every file that the drawing is saved to. A face that a person chose stays, and so do all the rows of a text whose first row names one, and those of a file of another program.
//!
//! Every input is built here.

use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use serde_json::{Value, json};

use crate::run;
use crate::support::native_common::{Dir, opened, pinned};
use crate::support::odg_build::content_of;

/// The words of the box: three runs, once the middle word has a look of its own.
const WORDS: &str = "plain marked end";

/// A new drawing with one box, whose words have the look `all` and the middle one `middle` as well.
fn drawn(all: &Value, middle: &Value) -> Session {
    let mut s = pinned();
    run(&mut s, "file.new", json!({}));
    let id = crate::draw::shapes::edit::drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "shape.set_text", json!({ "id": id, "text": WORDS }));
    for (look, part) in [(all, None), (middle, Some((6, 12)))] {
        let mut call = look.clone();
        call["ids"] = json!([id]);
        if let Some((start, end)) = part {
            (call["start"], call["end"]) = (json!(start), json!(end));
        }
        if look != &json!({}) {
            run(&mut s, "text.format", call);
        }
    }
    s
}

/// Saves `s` as `name` with nothing named by the check, and opens the file.
fn by_way_of(s: &mut Session, dir: &Dir, name: &str) -> Session {
    let said = run(s, "file.save_as", json!({ "path": dir.path(name) }));
    assert_eq!(said["checked"]["classes"], json!([]), "{name}: {said}");
    opened(&dir.path(name))
}

/// The faces that the rows of letters of the first shape name in the drawing, in the order of the rows.
fn faces_held(s: &Session) -> Vec<Option<String>> {
    let shape = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap();
    let rows = shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Character").flat_map(|section| section.rows.iter());
    rows.map(|row| row.cells.get("Font").and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned())).collect()
}

/// The faces that the rows of letters of the first shape name in the VSDX file at `path`: all the `Font` cells of each row.
fn faces_in_the_file(path: &str) -> Vec<Vec<String>> {
    let bytes = std::fs::read(path).unwrap();
    let package = diacraft_opc::Package::read(&bytes, &diacraft_opc::Limits::default()).unwrap();
    let name = package.parts().find(|name| name.ends_with("/page1.xml")).expect("a page").to_owned();
    let page = diacraft_opc::xml::parse(package.part(&name).expect("listed")).unwrap();
    let shape = page.child("Shapes").and_then(|shapes| shapes.child("Shape")).expect("a shape");
    let letters = shape.children_named("Section").find(|section| section.attr("N") == Some("Character")).expect("rows of letters");
    let faces = |row: &diacraft_opc::xml::El| -> Vec<String> {
        row.children_named("Cell").filter(|cell| cell.attr("N") == Some("Font")).map(|cell| cell.attr("V").unwrap_or_default().to_owned()).collect()
    };
    letters.children_named("Row").map(faces).collect()
}

/// The fonts that the styles of the words name in the `.odg` at `path`.
fn fonts_named(path: &str) -> Vec<String> {
    let content = content_of(&std::fs::read(path).unwrap());
    content.split("style:font-name=\"").skip(1).map(|rest| rest.split('"').next().unwrap().to_owned()).collect()
}

/// Bold, red, underlined or larger: no part of the text names a font in the `.odg`, as none does in one that is saved straight from the drawing.
#[test]
fn a_word_with_a_look_of_its_own_names_no_font_after_a_vsdx_file() {
    for look in [json!({ "bold": true }), json!({ "color": "#FF0000" }), json!({ "underline": true }), json!({ "size": 20 })] {
        let dir = Dir::new();
        let mut s = drawn(&json!({}), &look);
        for name in ["a.vsdx", "b.odg", "c.vsdx", "d.diacraft", "e.odg"] {
            s = by_way_of(&mut s, &dir, name);
            assert!(faces_held(&s).iter().all(Option::is_none), "{look}, {name}: {:?}", faces_held(&s));
        }
        assert_eq!([fonts_named(&dir.path("b.odg")), fonts_named(&dir.path("e.odg"))], [Vec::<String>::new(), Vec::new()], "{look}");
        for name in ["a.vsdx", "c.vsdx"] {
            let rows = faces_in_the_file(&dir.path(name));
            assert_eq!(rows.get(1..), Some(&[vec!["Calibri".to_owned()], vec!["Calibri".to_owned()]][..]), "{look}, {name}: each row past the first");
        }
    }
}

/// A word in another face than the default one keeps it, and the words after it have none again.
#[test]
fn a_word_in_a_face_of_its_own_keeps_it() {
    let dir = Dir::new();
    let mut s = by_way_of(&mut drawn(&json!({}), &json!({ "font": "Carlito", "bold": true })), &dir, "a.vsdx");
    let held = faces_held(&s);
    assert_eq!((held.get(1), held.get(2)), (Some(&Some("Carlito".to_owned())), Some(&None)), "{held:?}");
    by_way_of(&mut s, &dir, "b.odg");
    assert_eq!(fonts_named(&dir.path("b.odg")), ["Carlito"]);
}

/// A text that was given the default face whole names it in its first row, and in every other: each part names it in the `.odg` too.
#[test]
fn a_text_whose_first_row_names_a_face_keeps_the_face_of_every_row() {
    for face in ["Calibri", "Carlito"] {
        let dir = Dir::new();
        let mut s = by_way_of(&mut drawn(&json!({ "font": face }), &json!({ "bold": true })), &dir, "a.vsdx");
        assert!(faces_held(&s).iter().all(|held| held.as_deref() == Some(face)), "{face}: {:?}", faces_held(&s));
        by_way_of(&mut s, &dir, "b.odg");
        let named = fonts_named(&dir.path("b.odg"));
        assert!(named.len() >= 2 && named.iter().all(|name| name == face), "{face}: {named:?}");
    }
}

/// A file that was opened and is saved with no edit has the bytes that it had. One whose words are formatted or whose box is moved states one face in each row past the first, as before.
#[test]
fn a_save_into_the_file_keeps_the_faces_that_it_states() {
    let dir = Dir::new();
    let mut s = by_way_of(&mut drawn(&json!({}), &json!({ "bold": true })), &dir, "a.vsdx");
    let bytes = std::fs::read(dir.path("a.vsdx")).unwrap();
    run(&mut s, "file.save", json!({}));
    assert_eq!(std::fs::read(dir.path("a.vsdx")).unwrap(), bytes, "no edit");
    let id = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
    // (The words are three runs, and four once a part of the first is slanted.)
    for (command, params, runs) in [
        ("shape.move", json!({ "ids": [id], "dx": 1.0, "dy": 0.0 }), 3),
        ("text.format", json!({ "ids": [id], "start": 6, "end": 12, "color": "#FF0000" }), 3),
        ("text.format", json!({ "ids": [id], "start": 0, "end": 5, "italic": true }), 4),
    ] {
        run(&mut s, command, params);
        let said = run(&mut s, "file.save", json!({}));
        assert_eq!(said["checked"]["classes"], json!([]), "{command}: {said}");
        let rows = faces_in_the_file(&dir.path("a.vsdx"));
        assert_eq!(rows.get(1..), Some(&vec![vec!["Calibri".to_owned()]; runs - 1][..]), "{command}: {rows:?}");
        let bytes = std::fs::read(dir.path("a.vsdx")).unwrap();
        run(&mut s, "file.save", json!({}));
        assert_eq!(std::fs::read(dir.path("a.vsdx")).unwrap(), bytes, "{command}: a second save is no edit");
    }
}

/// The default face that a person chose for one word: a second save of the session is no edit, and the file says the same as for a word that was never given one.
#[test]
fn the_default_face_chosen_for_one_word_is_saved_once() {
    let dir = Dir::new();
    let mut s = drawn(&json!({}), &json!({ "font": "Calibri" }));
    drop(by_way_of(&mut s, &dir, "a.vsdx"));
    let bytes = std::fs::read(dir.path("a.vsdx")).unwrap();
    run(&mut s, "file.save", json!({}));
    assert_eq!(std::fs::read(dir.path("a.vsdx")).unwrap(), bytes);
}

/// A file of another program keeps the face of each of its rows, whatever its first row says.
#[test]
fn a_file_of_another_program_keeps_the_faces_of_its_rows() {
    let dir = Dir::new();
    let cells = r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Section N="Character"><Row IX="0"><Cell N="Size" V="0.2"/></Row><Row IX="1"><Cell N="Font" V="Calibri"/><Cell N="Size" V="0.2"/></Row></Section><Text><cp IX="0"/>plain <cp IX="1"/>marked</Text>"#;
    let foreign = VsdxBuilder::new().face_names(r#"<FaceName NameU="Calibri"/>"#).page(PageSpec::new(1, "Page-1").shapes(&shape(1, cells))).build();
    let s = opened(&dir.write("other.vsdx", &foreign));
    assert_eq!(faces_held(&s), [None, Some("Calibri".to_owned())]);
}
