//! A master window knows its master, and not only its master's number: a new master takes the number of a deleted one, and an Undo can put
//! the deleted one back at that number while the new one's window is open.
//!
//! Each test names the wrong result it catches.

use diacraft_engine::Session;
use diacraft_engine::test_support::side_document;
use serde_json::{Value, json};

use super::master_window::drawing;
use crate::stencil::store::stencil_open::num;
use crate::{check_session, run};

const GONE: &str = "The master is no longer in the drawing: close the window without updating.";

fn run_in_drawing(s: &mut Session, command: &str, params: Value) {
    run(s, "document.run", json!({"document": "drawing", "command": command, "params": params}));
}

/// Draws a rectangle of 1 by 2 in the active document.
fn draw(s: &mut Session) {
    run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 3.0]]}));
}

/// `master.edit` of the master `master` of `stencil`, the drawing's own for `None`. → the answer.
fn edit(s: &mut Session, stencil: Option<&str>, master: u32) -> Value {
    let params = stencil.map_or_else(|| json!({"master": master}), |id| json!({"stencil": id, "master": master}));
    run(s, "master.edit", params)
}

fn window_id(answer: &Value) -> String {
    answer["document"].as_str().expect("a window").to_owned()
}

/// The name of the master `master` of the document `owner`.
fn name_of(s: &Session, owner: &str, master: u32) -> Option<String> {
    side_document(s, owner).and_then(|doc| doc.master(master).and_then(|m| m.name.as_deref().map(str::to_owned)))
}

/// Box (number 1) is deleted, a new master takes its number and is opened in a window with a rectangle drawn in it, and two Undos in
/// the drawing give Box back. → the session and that window.
fn with_another_master_at_the_number() -> (Session, String) {
    let mut s = drawing();
    run(&mut s, "master.delete", json!({"masters": [1]}));
    let made = run(&mut s, "master.new", json!({"name": "Other"}));
    assert_eq!(made["id"], 1, "the new master takes the number of Box: {made}");
    let window = window_id(&edit(&mut s, None, 1));
    draw(&mut s);
    run_in_drawing(&mut s, "edit.undo", json!({"steps": 2}));
    assert_eq!(name_of(&s, "drawing", 1).as_deref(), Some("Box"), "the Undo gives Box back");
    (s, window)
}

/// Catches an Update that writes the window of one master over another one that has its number: the master is lost and its instances
/// follow the wrong shapes.
#[test]
fn an_update_is_refused_when_an_undo_put_another_master_at_the_number() {
    let (mut s, window) = with_another_master_at_the_number();
    let before = side_document(&s, "drawing").unwrap();
    let error = s.execute("master.close", &json!({"document": window, "update": true})).expect_err("the Update is refused").to_string();
    assert!(error.ends_with(GONE), "{error}");
    assert!(side_document(&s, "drawing").unwrap() == before, "nothing of the drawing changes");
    run(&mut s, "master.close", json!({"document": window, "update": false}));
    assert_eq!(check_session(&s), Ok(()));
}

/// Catches Edit Master on Box that brings the window of the other master to the front, where the person draws on Box unawares.
#[test]
fn edit_master_opens_the_master_that_has_the_number_now_and_not_the_window_of_another() {
    let (mut s, window) = with_another_master_at_the_number();
    let opened = edit(&mut s, None, 1);
    assert_eq!((&opened["already_open"], &opened["name"]), (&json!(false), &json!("Box")), "{opened}");
    assert_ne!(window_id(&opened), window);
    let shown = side_document(&s, &window_id(&opened)).unwrap();
    assert_eq!(num(&shown, 1, 1, "Width"), 2.0, "the window holds Box's own shape");
}

/// Catches a master that cannot be renamed or deleted because the window of another master with its number is open.
#[test]
fn a_master_is_renamed_and_deleted_while_the_window_of_another_with_its_number_is_open() {
    let (mut s, _) = with_another_master_at_the_number();
    run_in_drawing(&mut s, "master.rename", json!({"master": 1, "name": "Crate"}));
    assert_eq!(name_of(&s, "drawing", 1).as_deref(), Some("Crate"));
    run_in_drawing(&mut s, "master.delete", json!({"masters": [1]}));
    assert_eq!(side_document(&s, "drawing").unwrap().masters.len(), 0);
}

/// Catches a window that tells masters apart by `UniqueID` or `BaseID`: a copy that Cut and Paste put at the number has those of the
/// master that was cut.
#[test]
fn a_copy_of_the_master_at_its_number_is_another_master_to_the_window() {
    let mut s = drawing();
    run(&mut s, "master.cut", json!({"masters": [1]}));
    let pasted = run(&mut s, "master.paste", json!({"stencil": "document"}));
    assert_eq!(pasted["added"][0]["id"], 1, "{pasted}");
    let window = window_id(&edit(&mut s, None, 1));
    run_in_drawing(&mut s, "edit.undo", json!({"steps": 2}));
    let error = s.execute("master.close", &json!({"document": window, "update": true})).expect_err("the Update is refused").to_string();
    assert!(error.ends_with(GONE), "{error}");
    assert_eq!(edit(&mut s, None, 1)["already_open"], false);
}

/// Catches a window that stays shut out of its own master after a Redo brought that master back.
#[test]
fn after_the_redos_the_window_is_its_masters_again() {
    let (mut s, window) = with_another_master_at_the_number();
    run_in_drawing(&mut s, "edit.redo", json!({"steps": 2}));
    assert_eq!(name_of(&s, "drawing", 1).as_deref(), Some("Other"));
    let again = edit(&mut s, None, 1);
    assert_eq!((window_id(&again), &again["already_open"]), (window.clone(), &json!(true)));
    run(&mut s, "master.close", json!({"document": window, "update": true}));
    let drawing = side_document(&s, "drawing").unwrap();
    assert_eq!(drawing.masters.iter().next().map(|m| m.shapes.len()), Some(1), "the rectangle is in Other");
    assert_eq!(check_session(&s), Ok(()));
}

/// Catches a window that knows its master by what a change of the master alters: a rename gives it another `UniqueID`, and the Undo of
/// the rename the old one.
#[test]
fn a_window_updates_its_master_when_an_undo_changed_the_masters_identity() {
    let mut s = drawing();
    run(&mut s, "master.rename", json!({"master": 1, "name": "Crate"}));
    let window = window_id(&edit(&mut s, None, 1));
    run(&mut s, "sheet.set_cell", json!({"id": 1, "page": 1, "cell": "FillForegnd", "formula": "4"}));
    run_in_drawing(&mut s, "edit.undo", json!({}));
    run(&mut s, "master.close", json!({"document": window, "update": true}));
    assert_eq!(name_of(&s, "drawing", 1).as_deref(), Some("Box"));
    assert_eq!(num(&side_document(&s, "drawing").unwrap(), 1, 10, "FillForegnd"), 4.0, "the instance follows");
}

/// Catches a window that an Undo of Master Changes opened again and that does not find its master.
#[test]
fn the_window_an_undo_opened_again_is_its_masters() {
    let mut s = drawing();
    let window = window_id(&edit(&mut s, None, 1));
    run(&mut s, "sheet.set_cell", json!({"id": 1, "page": 1, "cell": "FillForegnd", "formula": "4"}));
    run(&mut s, "master.close", json!({"document": window, "update": true}));
    let undone = run(&mut s, "edit.undo", json!({"window": true}));
    assert_eq!(undone["master_window"]["reopened"], true, "{undone}");
    let again = edit(&mut s, None, 1);
    assert_eq!(again["already_open"], true, "{again}");
    run(&mut s, "master.close", json!({"document": again["document"], "update": true}));
    assert_eq!(num(&side_document(&s, "drawing").unwrap(), 1, 10, "FillForegnd"), 4.0);
}

/// The same fault in a stencil open for editing, whose steps are in the drawing's history.
#[test]
fn in_a_stencil_too_the_window_of_another_master_writes_nothing() {
    let mut s = drawing();
    let id = run(&mut s, "stencil.new", json!({}))["id"].as_str().expect("a stencil").to_owned();
    let owner = format!("stencil:{id}");
    run(&mut s, "master.new", json!({"stencil": id, "name": "Box"}));
    run(&mut s, "master.delete", json!({"stencil": id, "masters": [1]}));
    run(&mut s, "master.new", json!({"stencil": id, "name": "Other"}));
    let window = window_id(&edit(&mut s, Some(&id), 1));
    draw(&mut s);
    run_in_drawing(&mut s, "edit.undo", json!({"steps": 2}));
    assert_eq!(name_of(&s, &owner, 1).as_deref(), Some("Box"));
    let error = s.execute("master.close", &json!({"document": window, "update": true})).expect_err("the Update is refused").to_string();
    assert!(error.ends_with(GONE), "{error}");
    let opened = edit(&mut s, Some(&id), 1);
    assert_eq!((&opened["already_open"], &opened["name"]), (&json!(false), &json!("Box")), "{opened}");
}
