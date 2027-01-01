//! **Protect Document**: the boxes Styles, Shapes, Preview, Backgrounds and Master shapes (`document.protect`), and what each one stops.
//!
//! A refusal is told in words that name the box and where it is taken off, changes nothing and records no step. A drawing with no box on is as before.

use std::sync::Arc;

use diacraft_container::zip::Archive;
use diacraft_doc::{Placed, RawAttrs, RawElement, RawNode, Style};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::Dir;
use crate::{blank_session, run, snapshot};

const BOXES: [&str; 5] = ["styles", "shapes", "preview", "backgrounds", "masters"];

fn boxes(s: &mut Session) -> [bool; 5] {
    let answer = run(s, "document.protection", json!({}));
    BOXES.map(|name| answer[name].as_bool().unwrap_or_else(|| panic!("{name} is not answered: {answer}")))
}

/// `document.protect` with the boxes `on` turned on and the others left.
fn protect(s: &mut Session, on: &[&str]) -> Value {
    let mut params = serde_json::Map::new();
    for name in on {
        params.insert((*name).to_owned(), json!(true));
    }
    run(s, "document.protect", Value::Object(params))
}

/// Writes the box `word` of the drawing's settings as a file holds it, so that a test reaches the act it is about.
pub(crate) fn file_holds(s: &mut Session, word: &str) {
    s.edit("test: a box a file holds", |d| {
        let value = RawElement { name: Arc::from(word), attrs: RawAttrs::new(), children: vec![RawNode::Text(Arc::from("1"))] };
        let settings = RawElement { name: Arc::from("DocumentSettings"), attrs: RawAttrs::new(), children: vec![RawNode::Element(value)] };
        d.passthrough.nodes_mut().insert(0, Placed { after: 0, node: RawNode::Element(settings) });
        Ok(())
    })
    .unwrap();
}

/// Runs the command `id` that must be refused, saying every word of `words`, with nothing changed and no step recorded.
#[track_caller]
fn refused(s: &mut Session, id: &str, params: Value, words: &[&str]) {
    let before = snapshot(s);
    let error = s.execute(id, &params).map(|v| panic!("`{id}` {params} was not refused: {v}")).unwrap_err().to_string();
    for word in words {
        assert!(error.contains(word), "`{id}` refused without `{word}`: {error}");
    }
    assert!(snapshot(s) == before, "`{id}` changed something though refused");
}

/// A landscape drawing with a background page "Back" of one rectangle, and a rectangle on page 1.
fn with_background() -> Session {
    let mut s = blank_session();
    run(&mut s, "page.add", json!({"name": "Back", "background": true}));
    drop_shape(&mut s, "rectangle", 2.0, 2.0);
    run(&mut s, "shape.draw", json!({"page": 2, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]}));
    s
}

/// A style a person made, `ID` `id`, with no cells of its own.
fn user_style(s: &mut Session, id: u32, name: &str) {
    let name: Arc<str> = Arc::from(name);
    s.edit("test: a style", |d| {
        d.styles.push(Arc::new(Style { id, name: Some(Arc::clone(&name)), name_u: Some(Arc::clone(&name)), ..Style::default() }));
        Ok(())
    })
    .unwrap();
}

/// The first shape of page 1.
fn first_shape(s: &Session) -> u32 {
    doc(s).pages.iter().next().unwrap().shapes.iter().next().unwrap().id
}

// ---- the boxes -------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_five_boxes_are_set_and_a_change_is_one_undo_step() {
    let mut s = blank_session();
    assert_eq!(boxes(&mut s), [false; 5]);
    let steps = s.history().unwrap().undo_len();
    assert_eq!(protect(&mut s, &BOXES)["changed"], json!(true));
    assert_eq!(boxes(&mut s), [true; 5]);
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Protect Document"));
    assert_eq!(protect(&mut s, &BOXES)["changed"], json!(false), "the same boxes again");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "no step for no change");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(boxes(&mut s), [false; 5]);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(boxes(&mut s), [true; 5]);
    run(&mut s, "document.protect", json!({"styles": false}));
    assert_eq!(boxes(&mut s), [false, true, true, true, true], "a box that is not named stays");
}

#[test]
fn document_protect_needs_a_box() {
    let mut s = blank_session();
    let error = s.execute("document.protect", &json!({})).unwrap_err().to_string();
    assert!(error.contains("styles") && error.contains("masters"), "{error}");
}

#[test]
fn the_preview_box_is_the_lockpreview_cell_of_the_drawings_sheet() {
    let mut s = blank_session();
    let held = |s: &Session| doc(s).sheet.cell("LockPreview").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
    assert_eq!(held(&s), None);
    protect(&mut s, &["preview"]);
    assert_eq!(held(&s), Some(1.0));
    run(&mut s, "document.protect", json!({"preview": false}));
    assert_eq!(held(&s), Some(0.0));
    run(&mut s, "sheet.set_cell", json!({"document": true, "cell": "LockPreview", "formula": "1"}));
    assert!(boxes(&mut s)[2], "a cell set in the ShapeSheet ticks the box");
}

#[test]
fn the_shapes_box_stops_the_selection_of_a_locked_shape() {
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let id = first_shape(&s);
    run(&mut s, "shape.protect", json!({"ids": [id], "page": 1, "locks": {"LockSelect": true}}));
    assert!(diacraft_engine::draw::protect::unselectable(doc(&s), 1).unwrap().is_empty(), "the box is off");
    protect(&mut s, &["shapes"]);
    assert!(diacraft_engine::draw::protect::unselectable(doc(&s), 1).unwrap().contains(&id));
}

// ---- background pages ------------------------------------------------------------------------------------------------------------------

#[test]
fn background_protection_stops_the_deleting_of_a_background_page_and_nothing_else() {
    let mut s = with_background();
    file_holds(&mut s, "ProtectBkgnds");
    refused(&mut s, "page.delete", json!({"id": 2}), &["Backgrounds", "Protect Document"]);
    refused(&mut s, "command.batch", json!({"commands": [{"command": "page.delete", "params": {"id": 2}}]}), &["Backgrounds"]);
    // The page is set up, named and drawn on as before, and a page may take it or lose it.
    run(&mut s, "page.rename", json!({"id": 2, "name": "Other"}));
    run(&mut s, "shape.draw", json!({"page": 2, "tool": "rectangle", "points": [[3.0, 3.0], [4.0, 4.0]]}));
    run(&mut s, "page.background", json!({"page": 1, "background": 2}));
    // A page that is no background is deleted.
    run(&mut s, "page.add", json!({"name": "Second"}));
    run(&mut s, "page.delete", json!({"id": 3}));
    assert_eq!(doc(&s).pages.len(), 2);
}

#[test]
fn undo_and_redo_are_never_refused() {
    let mut s = blank_session();
    file_holds(&mut s, "ProtectMasters");
    // A drop brings its master in; its undo takes the master away again, and its redo brings it back.
    drop_shape(&mut s, "ellipse", 2.0, 2.0);
    assert_eq!(doc(&s).masters.len(), 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s).masters.len(), 0);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(doc(&s).masters.len(), 1);
}

#[test]
fn a_batch_is_judged_as_one_command() {
    let mut s = blank_session();
    user_style(&mut s, 7, "Mine");
    // A first rename marks the name as a person's own, which a rename back does not take off: made before the box, so that the batch can end where it began.
    run(&mut s, "style.rename", json!({"id": 7, "name": "Other"}));
    run(&mut s, "style.rename", json!({"id": 7, "name": "Mine"}));
    file_holds(&mut s, "ProtectStyles");
    // A batch whose end leaves the styles as they were changes nothing of them.
    run(
        &mut s,
        "command.batch",
        json!({"commands": [
            {"command": "style.rename", "params": {"id": 7, "name": "Other"}},
            {"command": "style.rename", "params": {"id": 7, "name": "Mine"}},
        ]}),
    );
    // A batch that ends with another name is refused whole: the shape on page 1 is not made either.
    refused(
        &mut s,
        "command.batch",
        json!({"commands": [
            {"command": "shape.draw", "params": {"page": 1, "tool": "rectangle", "points": [[3.0, 3.0], [4.0, 4.0]]}},
            {"command": "style.rename", "params": {"id": 7, "name": "Other"}},
        ]}),
        &["Styles"],
    );
}

// ---- master shapes ---------------------------------------------------------------------------------------------------------------------

#[test]
fn master_protection_keeps_the_masters_and_lets_a_shape_be_dropped() {
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 2.0, 2.0);
    drop_shape(&mut s, "ellipse", 4.0, 4.0);
    let ellipse = doc(&s).pages.iter().next().unwrap().shapes.iter().nth(1).unwrap().id;
    run(&mut s, "shape.delete", json!({"page": 1, "ids": [ellipse]}));
    file_holds(&mut s, "ProtectMasters");
    let words = ["Master shapes", "Protect Document"];
    refused(&mut s, "master.rename", json!({"master": "Rectangle", "name": "Box"}), &words);
    refused(&mut s, "master.delete", json!({"masters": ["Ellipse"]}), &words);
    refused(&mut s, "master.new", json!({}), &words);
    let shape = first_shape(&s);
    refused(&mut s, "master.from_shapes", json!({"page": 1, "shapes": [shape]}), &words);
    refused(&mut s, "master.edit", json!({"master": "Rectangle"}), &words);
    // A drop is a new shape and no edit of a master: it goes, with the copy of the master it needs.
    drop_shape(&mut s, "rectangle", 6.0, 6.0);
    drop_shape(&mut s, "triangle", 6.0, 3.0);
}

// ---- styles ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn style_protection_keeps_the_styles_and_lets_a_shape_take_one() {
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 2.0, 2.0);
    user_style(&mut s, 7, "Mine");
    file_holds(&mut s, "ProtectStyles");
    let words = ["Styles", "Protect Document"];
    refused(&mut s, "style.rename", json!({"id": 7, "name": "Theirs"}), &words);
    refused(&mut s, "sheet.set_cell", json!({"style": 7, "cell": "LineWeight", "formula": "0.03 in"}), &words);
    refused(&mut s, "style.add", json!({"name": "New"}), &words);
    refused(&mut s, "style.set", json!({"id": 7, "hidden": true}), &words);
    refused(&mut s, "style.delete", json!({"id": 7}), &words);
    let shape = first_shape(&s);
    run(&mut s, "style.apply", json!({"id": 7, "ids": [shape], "page": 1}));
    drop_shape(&mut s, "ellipse", 4.0, 4.0);
}

// ---- the file --------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_boxes_go_round_through_the_three_formats() {
    for name in ["a.vsdx", "a.diacraft", "a.odg"] {
        let dir = Dir::new();
        let mut s = with_background();
        protect(&mut s, &BOXES);
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": dir.path(name)}));
        assert_eq!(boxes(&mut t), [true; 5], "{name}");
    }
}

#[test]
fn an_opened_protected_drawing_is_edited_and_keeps_its_background_page() {
    let dir = Dir::new();
    let mut s = with_background();
    protect(&mut s, &["styles", "backgrounds", "masters"]);
    run(&mut s, "file.save_as", json!({"path": dir.path("a.diacraft")}));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": dir.path("a.diacraft")}));
    drop_shape(&mut t, "ellipse", 4.0, 4.0);
    refused(&mut t, "page.delete", json!({"id": 2}), &["Backgrounds"]);
}

#[test]
fn a_copy_of_a_file_has_no_protected_preview_and_keeps_the_other_boxes() {
    let dir = Dir::new();
    let mut s = blank_session();
    protect(&mut s, &BOXES);
    run(&mut s, "file.save_as", json!({"path": dir.path("a.diacraft")}));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": dir.path("a.diacraft"), "as_copy": true}));
    assert_eq!(boxes(&mut t), [true, true, false, true, true]);
}

/// The picture of the first page a `.diacraft` file holds, if it holds one.
fn preview_of(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut archive = Archive::read(bytes, &diacraft_container::Limits::default()).unwrap();
    let at = archive.position("preview.png")?;
    Some(archive.inflate(at, &mut diacraft_container::Work::default()).unwrap())
}

#[test]
fn the_preview_box_keeps_the_picture_a_file_has() {
    let dir = Dir::new();
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 2.0, 2.0);
    run(&mut s, "file.save_as", json!({"path": dir.path("a.diacraft")}));
    let kept = preview_of(&dir.read("a.diacraft")).expect("a picture of the first page");
    protect(&mut s, &["preview"]);
    drop_shape(&mut s, "ellipse", 6.0, 4.0);
    run(&mut s, "file.save", json!({}));
    assert_eq!(preview_of(&dir.read("a.diacraft")), Some(kept), "the picture is the one the file had");
    // A drawing that has no picture gets none.
    let mut t = blank_session();
    drop_shape(&mut t, "rectangle", 2.0, 2.0);
    protect(&mut t, &["preview"]);
    run(&mut t, "file.save_as", json!({"path": dir.path("b.diacraft")}));
    assert_eq!(preview_of(&dir.read("b.diacraft")), None);
}

#[test]
fn the_preview_box_keeps_the_picture_of_an_odg_file_too() {
    let dir = Dir::new();
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 2.0, 2.0);
    run(&mut s, "file.save_as", json!({"path": dir.path("a.odg")}));
    let read = |name: &str| crate::support::odg_build::part_bytes(&dir.read(name), "Thumbnails/thumbnail.png");
    let kept = read("a.odg").expect("a picture of the first page");
    protect(&mut s, &["preview"]);
    drop_shape(&mut s, "ellipse", 6.0, 4.0);
    run(&mut s, "file.save", json!({}));
    assert_eq!(read("a.odg"), Some(kept), "the picture is the one the file had");
    let mut t = blank_session();
    drop_shape(&mut t, "rectangle", 2.0, 2.0);
    protect(&mut t, &["preview"]);
    run(&mut t, "file.save_as", json!({"path": dir.path("b.odg")}));
    assert_eq!(read("b.odg"), None);
}

#[test]
fn master_protection_refuses_the_update_of_a_master_window_opened_before() {
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let master = doc(&s).masters.iter().next().unwrap().id;
    let window = run(&mut s, "master.edit", json!({"master": master}))["document"].clone();
    let page = doc(&s).pages.iter().next().unwrap().id;
    run(&mut s, "shape.drop", json!({"master": "ellipse", "page": page, "x": 3.0, "y": 3.0}));
    run(&mut s, "document.activate", json!({"document": "drawing"}));
    protect(&mut s, &["masters"]);
    let held = doc(&s).masters.clone();
    run(&mut s, "document.activate", json!({"document": window}));
    refused(&mut s, "master.close", json!({"update": true}), &["Master shapes", "Protect Document"]);
    run(&mut s, "document.activate", json!({"document": "drawing"}));
    assert!(doc(&s).masters == held, "the master is as it was");
}
