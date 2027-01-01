//! An Undo of Master Changes gives the window of the master back with the changes in it, through `Session::execute`: `edit.undo {window}`, what a program is told, and what a Redo
//! does with the window.
//!
//! Each test names the wrong result it catches.

use diacraft_engine::Session;
use diacraft_engine::test_support::{active_id, is_open, side_document, side_undo_steps};
use serde_json::{Value, json};

use super::master_window::drawing;
use crate::draw::shapes::edit::doc;
use crate::stencil::store::stencil_open::num;
use crate::{blank_session, check_session, run};

const CHANGES: &str = "Master Changes";

/// The fills the two instances of Box show on the page of the drawing.
fn fills(s: &Session) -> [f64; 2] {
    let drawing = s.drawing_document().unwrap();
    [10, 11].map(|id| num(drawing, 1, id, "FillForegnd"))
}

/// The fill and the height of the shape in the window of the master, which is the active document.
fn in_window(s: &Session) -> (f64, f64) {
    (num(doc(s), 1, 1, "FillForegnd"), num(doc(s), 1, 1, "Height"))
}

fn set(s: &mut Session, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": 1, "page": 1, "cell": cell, "formula": formula}));
}

fn edit_box(s: &mut Session) -> String {
    run(s, "master.edit", json!({"master": "Box"}))["document"].as_str().unwrap().to_owned()
}

/// Box opened, its fill made 3 and then its height 1.5, and the window closed with Update. The instances were 2.
fn updated() -> Session {
    let mut s = drawing();
    assert_eq!(fills(&s), [2.0, 2.0]);
    edit_box(&mut s);
    set(&mut s, "FillForegnd", "3");
    set(&mut s, "Height", "1.5");
    run(&mut s, "master.close", json!({"update": true}));
    assert_eq!((fills(&s), active_id(&s).as_str()), ([3.0, 3.0], "drawing"));
    s
}

fn undo_with_window(s: &mut Session) -> Value {
    run(s, "edit.undo", json!({"window": true}))
}

fn next_undo(s: &Session) -> Option<&str> {
    s.history().unwrap().next_undo_label()
}

fn documents(s: &mut Session) -> usize {
    run(s, "document.list", json!({}))["documents"].as_array().unwrap().len()
}

fn unsaved(s: &mut Session, id: &str) -> bool {
    let list = run(s, "document.list", json!({}));
    list["documents"].as_array().unwrap().iter().find(|entry| entry["id"] == id).unwrap()["unsaved"].as_bool().unwrap()
}

/// One Undo gives the instances back and opens the window with the changes and its own steps. No closes it and leaves the drawing's Redo, which writes the Update again in one step. Catches
/// a window that comes back as the master is, one with no steps, and a Redo that is lost.
#[test]
fn an_undo_of_an_update_opens_the_window_with_the_changes_and_its_steps() {
    let mut s = updated();
    let answer = undo_with_window(&mut s);
    let window = active_id(&s);
    assert_eq!(answer["label"], CHANGES);
    assert_eq!(answer["master_window"], json!({"owner": "drawing", "master": 1, "reopened": true, "document": window}));
    assert_eq!((fills(&s), in_window(&s)), ([2.0, 2.0], (3.0, 1.5)));
    assert!(unsaved(&mut s, &window), "a changed window");
    assert_eq!(side_undo_steps(&s, &window), Some(2));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(in_window(&s), (3.0, 1.0), "its own last step");
    run(&mut s, "master.close", json!({"update": false}));
    assert_eq!((fills(&s), documents(&mut s)), ([2.0, 2.0], 1));
    assert_eq!(run(&mut s, "edit.redo", json!({}))["label"], CHANGES);
    assert_eq!((fills(&s), next_undo(&s)), ([3.0, 3.0], Some(CHANGES)));
    check_session(&s).unwrap();
}

/// A Redo closes the window that the Undo opened, with no question, and the next Undo opens it again. A window changed since stays with what it holds, behind the drawing. Catches a window left
/// open over a master it no longer changes, and a change that a Redo throws away.
#[test]
fn a_redo_closes_the_window_again_unless_it_was_changed() {
    let mut s = updated();
    for _ in 0..2 {
        undo_with_window(&mut s);
        let window = active_id(&s);
        run(&mut s, "document.activate", json!({"document": "drawing"}));
        run(&mut s, "edit.redo", json!({}));
        assert_eq!((fills(&s), is_open(&s, &window)), ([3.0, 3.0], Ok(false)));
    }
    // From the window itself, by a program: the drawing is in front once the window has closed.
    undo_with_window(&mut s);
    run(&mut s, "document.run", json!({"document": "drawing", "command": "edit.redo"}));
    assert_eq!((active_id(&s).as_str(), documents(&mut s)), ("drawing", 1));

    undo_with_window(&mut s);
    let window = active_id(&s);
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [4.0, 3.0]]}));
    run(&mut s, "document.activate", json!({"document": "drawing"}));
    run(&mut s, "edit.redo", json!({}));
    assert_eq!((fills(&s), active_id(&s).as_str()), ([3.0, 3.0], "drawing"));
    assert_eq!(side_document(&s, &window).unwrap().page(1).unwrap().shapes.len(), 2, "the new shape is in the window");
    check_session(&s).unwrap();
}

/// Yes in the window that opened again is a new Update: one step, which ends the drawing's Redo. Catches a second Update that is folded into the first.
#[test]
fn an_update_from_the_window_that_opened_again_is_a_new_step() {
    let mut s = updated();
    let steps = s.history().unwrap().undo_len();
    undo_with_window(&mut s);
    set(&mut s, "FillForegnd", "4");
    run(&mut s, "master.close", json!({"update": true}));
    let history = s.history().unwrap();
    assert_eq!((fills(&s), history.undo_len(), history.redo_len()), ([4.0, 4.0], steps, 0));
    undo_with_window(&mut s);
    assert_eq!((fills(&s), in_window(&s)), ([2.0, 2.0], (4.0, 1.5)));
}

/// A window of the master that is open already takes the page and the steps when nothing was changed in it, and keeps its own changes otherwise, with words. Catches two windows of one master,
/// and changes that are lost.
#[test]
fn a_window_that_is_open_takes_the_changes_or_keeps_its_own() {
    let mut s = updated();
    let window = edit_box(&mut s);
    run(&mut s, "document.activate", json!({"document": "drawing"}));
    let answer = undo_with_window(&mut s);
    assert_eq!((&answer["master_window"]["document"], active_id(&s), documents(&mut s)), (&json!(window), window.clone(), 2));
    assert_eq!((in_window(&s), side_undo_steps(&s, &window)), ((3.0, 1.5), Some(2)));

    let mut s = updated();
    let window = edit_box(&mut s);
    set(&mut s, "LineColor", "4");
    run(&mut s, "document.activate", json!({"document": "drawing"}));
    let answer = undo_with_window(&mut s);
    assert_eq!((active_id(&s), side_undo_steps(&s, &window), num(doc(&s), 1, 1, "LineColor")), (window.clone(), Some(1), 4.0));
    assert_eq!(
        answer["master_window"],
        json!({"owner": "drawing", "master": 1, "reopened": false, "document": window,
            "says": "The window of Box has other changes. Redo in the drawing brings back the ones that were undone."})
    );
    assert_eq!(fills(&s), [2.0, 2.0]);
}

/// The window opens for the last step taken back and for no other: not for the Undo of a later step, nor for one that goes back over the Update. Catches a window for a step that is still done.
#[test]
fn the_window_opens_only_for_the_last_step_taken_back() {
    let mut s = updated();
    run(&mut s, "master.rename", json!({"master": "Box", "name": "Crate"}));
    let answer = undo_with_window(&mut s);
    assert_eq!((answer.get("master_window"), documents(&mut s)), (None, 1), "the rename's Undo");
    let answer = undo_with_window(&mut s);
    assert_eq!((&answer["master_window"]["reopened"], documents(&mut s)), (&json!(true), 2));

    let mut s = drawing();
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [4.0, 3.0]]}));
    edit_box(&mut s);
    set(&mut s, "FillForegnd", "3");
    run(&mut s, "master.close", json!({"update": true}));
    let answer = run(&mut s, "edit.undo", json!({"steps": 2, "window": true}));
    assert_eq!((answer.get("master_window"), documents(&mut s)), (None, 1), "back over the Update to an older step");
}

/// With eight master windows open the ninth is not opened, and the answer says so. The Undo is made all the same. Catches an Undo that is refused for want of a window.
#[test]
fn with_no_room_for_a_window_the_undo_is_made_and_says_why() {
    let mut s = updated();
    for _ in 0..8 {
        run(&mut s, "master.new", json!({}));
    }
    for n in 0..8 {
        run(&mut s, "master.edit", json!({"master": format!("Master.{n}")}));
    }
    run(&mut s, "document.activate", json!({"document": "drawing"}));
    run(&mut s, "edit.undo", json!({"steps": 8}));
    let answer = undo_with_window(&mut s);
    assert_eq!(fills(&s), [2.0, 2.0]);
    assert_eq!(
        answer["master_window"],
        json!({"owner": "drawing", "master": 1, "reopened": false,
            "says": "The window of Box was not opened. At most 8 master windows are open at once: close one first."})
    );
    assert_eq!((active_id(&s).as_str(), documents(&mut s)), ("drawing", 9), "the drawing and eight windows");
}

/// A program that does not ask for the window is told of it, and nothing opens. Inside a batch an Undo is refused as ever, and through `document.run` the document in front stays in front.
/// Catches a program whose next command goes into a window that it did not open.
#[test]
fn a_program_is_told_of_the_window_and_gets_it_when_it_asks() {
    for params in [json!({}), json!({"window": false})] {
        let mut s = updated();
        let answer = run(&mut s, "edit.undo", params);
        assert_eq!(answer["master_window"], json!({"owner": "drawing", "master": 1, "reopened": false}));
        assert_eq!((active_id(&s).as_str(), documents(&mut s)), ("drawing", 1));
    }
    let mut s = updated();
    let batch = json!({"commands": [{"command": "edit.undo", "params": {"window": true}}]});
    assert!(s.execute("command.batch", &batch).is_err());
    assert_eq!((fills(&s), documents(&mut s)), ([3.0, 3.0], 1));
    let answer = run(&mut s, "document.run", json!({"document": "drawing", "command": "edit.undo", "params": {"window": true}}));
    assert_eq!(answer["result"]["master_window"]["reopened"], true);
    assert_eq!((active_id(&s).as_str(), documents(&mut s)), ("drawing", 2), "it is open behind the drawing");
}

/// The same for the master of a stencil: the step is the drawing's, the window's owner the stencil. Closing the stencil's window by No and the stencil leaves nothing behind. Catches a window
/// that opens over the drawing's master of that number.
#[test]
fn the_window_of_a_stencils_master_opens_again_too() {
    let mut s = blank_session();
    let id = run(&mut s, "stencil.new", json!({"units": "us"}))["id"].as_str().unwrap().to_owned();
    run(&mut s, "master.new", json!({"stencil": id, "name": "Crate"}));
    run(&mut s, "master.edit", json!({"stencil": id, "master": "Crate"}));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [4.0, 3.0]]}));
    run(&mut s, "master.close", json!({"update": true}));
    let owner = format!("stencil:{id}");
    let in_master = |s: &Session| side_document(s, &owner).unwrap().masters.iter().next().unwrap().shapes.len();
    assert_eq!(in_master(&s), 1);
    let answer = undo_with_window(&mut s);
    assert_eq!((&answer["master_window"]["owner"], in_master(&s), doc(&s).page(1).unwrap().shapes.len()), (&json!(owner), 0, 1));
    run(&mut s, "document.run", json!({"document": "drawing", "command": "edit.redo"}));
    assert_eq!((in_master(&s), active_id(&s).as_str(), documents(&mut s)), (1, "drawing", 2));
    run(&mut s, "stencil.close", json!({"id": id, "discard": true}));
    assert_eq!((s.history().unwrap().undo_len(), s.history().unwrap().total_bytes()), (0, 0));
}

/// The step holds the closed window, and what it takes counts with the drawing's history: it goes with the step. Catches a window that is kept for good.
#[test]
fn the_window_goes_with_the_step_that_keeps_it() {
    let mut s = updated();
    let kept = s.history().unwrap().undo_bytes();
    let held = s.held_memory().process;
    assert!(kept > 0);
    s.set_max_undos(0);
    assert_eq!(s.history().unwrap().total_bytes(), 0);
    assert!(s.held_memory().process < held, "the process holds less by the step and its window");
}
