//! `guide.move` and a guide's own move locks (`docs/commands/page.md`, "Guides"): an axis a lock holds is not moved, a guide
//! that is all that was asked for is refused in the words a locked shape is, and among several it stays and is named.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, id_of, num};
use crate::{Snapshot, blank_session, check_session, run, snapshot};

fn line(s: &mut Session, orientation: &str, at: f64) -> u32 {
    id_of(&run(s, "guide.add", json!({"page": 1, "orientation": orientation, "at": at})))
}

fn point(s: &mut Session, x: f64, y: f64) -> u32 {
    id_of(&run(s, "guide.add", json!({"page": 1, "x": x, "y": y})))
}

fn lock(s: &mut Session, id: u32, cell: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": "1"}));
}

fn pin(s: &Session, id: u32) -> (f64, f64) {
    (num(doc(s), id, "PinX"), num(doc(s), id, "PinY"))
}

fn state(s: &Session) -> Snapshot {
    Snapshot { journal: Vec::new(), ..snapshot(s) }
}

fn last(s: &Session) -> Option<&str> {
    s.history().and_then(|h| h.next_undo_label())
}

fn refused(s: &mut Session, params: &Value) -> String {
    let before = state(s);
    let words = s.execute("guide.move", params).expect_err("the move is refused").to_string();
    assert_eq!(state(s), before, "{words}: nothing changes");
    words
}

#[test]
fn a_locked_line_guide_alone_is_refused_in_the_words_of_the_lock() {
    let mut s = blank_session();
    let upright = line(&mut s, "vertical", 4.0);
    lock(&mut s, upright, "LockMoveX");
    for params in [json!({"id": upright, "at": 5.0}), json!({"ids": [upright], "dx": 1.0, "dy": 1.0})] {
        let words = refused(&mut s, &params);
        assert!(words.contains("is locked against moving left and right, so it was left where it was"), "{words}");
    }
    // The place it has is no step and no refusal.
    assert_eq!(run(&mut s, "guide.move", json!({"id": upright, "at": 4.0}))["moved"], json!(false));
    assert_eq!(pin(&s, upright), (4.0, 0.0));
}

#[test]
fn a_lock_on_the_other_axis_leaves_a_guide_free_to_move() {
    let mut s = blank_session();
    let upright = line(&mut s, "vertical", 4.0);
    lock(&mut s, upright, "LockMoveY");
    let answer = run(&mut s, "guide.move", json!({"id": upright, "at": 5.0}));
    assert_eq!((answer["moved"].clone(), answer["locked"].clone()), (json!(true), Value::Null), "{answer}");
    assert_eq!(pin(&s, upright).0, 5.0);
}

#[test]
fn a_locked_guide_among_several_stays_and_is_named_and_the_others_move() {
    let mut s = blank_session();
    let held = line(&mut s, "vertical", 2.0);
    let free = line(&mut s, "vertical", 5.0);
    lock(&mut s, held, "LockMoveX");
    let answer = run(&mut s, "guide.move", json!({"ids": [held, free], "dx": 1.0, "dy": 0.0, "keys": true}));
    assert_eq!((answer["moved"].clone(), answer["locked"].clone()), (json!(true), json!([held])), "{answer}");
    assert!(answer["says"].as_str().is_some_and(|w| w.contains("locked against moving left and right")), "{answer}");
    assert_eq!((pin(&s, held).0, pin(&s, free).0), (2.0, 6.0));
    assert_eq!(last(&s), Some("Move Objects"));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_guide_point_moves_on_the_axis_its_lock_leaves_free() {
    let mut s = blank_session();
    let p = point(&mut s, 2.0, 3.0);
    lock(&mut s, p, "LockMoveX");
    let answer = run(&mut s, "guide.move", json!({"id": p, "x": 4.0, "y": 5.0}));
    assert_eq!((answer["moved"].clone(), answer["locked"].clone()), (json!(true), json!([p])), "{answer}");
    assert_eq!(pin(&s, p), (2.0, 5.0));
    let answer = run(&mut s, "guide.move", json!({"ids": [p], "dx": 1.0, "dy": 1.0}));
    assert_eq!((answer["moved"].clone(), answer["locked"].clone()), (json!(true), json!([p])), "{answer}");
    assert_eq!(pin(&s, p), (2.0, 6.0));
    lock(&mut s, p, "LockMoveY");
    for params in [json!({"id": p, "x": 4.0, "y": 5.0}), json!({"ids": [p], "dx": 1.0, "dy": 1.0})] {
        let words = refused(&mut s, &params);
        assert!(words.contains("is locked against moving in any direction"), "{words}");
    }
}

#[test]
fn keys_names_the_step_move_objects_and_a_drag_of_one_line_names_it_set_pin() {
    let mut s = blank_session();
    let upright = line(&mut s, "vertical", 4.0);
    run(&mut s, "guide.move", json!({"id": upright, "at": 5.0}));
    assert_eq!(last(&s), Some("Set Pin"));
    run(&mut s, "guide.move", json!({"id": upright, "at": 6.0, "keys": true}));
    assert_eq!(last(&s), Some("Move Objects"));
}
