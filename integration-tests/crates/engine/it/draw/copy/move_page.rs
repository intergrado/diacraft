//! A drop of shapes on another page's tab (`shape.transfer_page`): a move lock holds a move, and the shapes arrive in the containers and lists of that page as
//! a paste's do.

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::{Value as Json, json};

use crate::draw::protect::protect::lock;
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run, snapshot};

fn new_page(s: &mut Session) -> u32 {
    id_of(&run(s, "page.add", json!({"name": "Other"})))
}

fn ids_of(said: &Json) -> Vec<u32> {
    said["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

fn number(s: &Session, page: u32, id: u32, cell: &str) -> f64 {
    let at = SheetRef::Shape(doc(s).find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id}")));
    Resolver::new(doc(s))
        .resolve(&at, &CellAddr::direct(cell))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref().and_then(|v| v.text().parse().ok())))
        .unwrap_or_else(|| panic!("shape {id} has no number in {cell}"))
}

fn middle(s: &Session, page: u32, id: u32) -> (f64, f64) {
    let corners = shape_corners(doc(s), page, id).unwrap();
    (corners.iter().map(|p| p.0).sum::<f64>() / 4.0, corners.iter().map(|p| p.1).sum::<f64>() / 4.0)
}

/// The containers that hold shape `id` of page `page`.
fn holders(s: &mut Session, page: u32, id: u32) -> Vec<u32> {
    let said = run(s, "container.info", json!({"ids": [id], "page": page}));
    said["held_by"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|h| h["containers"].as_array().unwrap().iter().map(|c| u32::try_from(c.as_u64().unwrap()).unwrap()))
        .collect()
}

/// A move of shape `id` to page `to` is refused in words that hold `words`, and neither page changes.
#[track_caller]
fn assert_held(s: &mut Session, id: u32, to: u32, words: &str) {
    let before = snapshot(s);
    let refused = s.execute("shape.transfer_page", &json!({"page": 1, "to": to, "ids": [id]})).expect_err("a move lock refuses the move").to_string();
    assert!(refused.contains(words), "{refused}");
    let after = snapshot(s);
    assert_eq!(after.document, before.document, "nothing moved");
    assert_eq!(after.undo_steps, before.undo_steps);
}

/// A group of two rectangles → the session, the group, the two and another page.
fn a_group() -> (Session, u32, u32, u32, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 5.0);
    let b = drop_shape(&mut s, "rectangle", 5.0, 5.0);
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    let other = new_page(&mut s);
    (s, group, a, b, other)
}

#[test]
fn a_move_lock_holds_a_member_of_a_group_on_a_tab() {
    for (cell, words) in [("LockMoveX", "is locked against moving left and right"), ("LockMoveY", "is locked against moving up and down")] {
        let (mut s, _, a, _, other) = a_group();
        lock(&mut s, a, cell, "1");
        assert_held(&mut s, a, other, words);
    }
}

#[test]
fn a_move_lock_holds_a_group_on_a_tab() {
    for (cell, words) in [("LockMoveX", "is locked against moving left and right"), ("LockMoveY", "is locked against moving up and down")] {
        let (mut s, group, _, _, other) = a_group();
        lock(&mut s, group, cell, "1");
        assert_held(&mut s, group, other, words);
    }
}

#[test]
fn a_locked_shape_of_a_container_holds_the_container_on_a_tab() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let c = id_of(&run(&mut s, "container.add", json!({"ids": [a]})));
    lock(&mut s, a, "LockMoveX", "1");
    let other = new_page(&mut s);
    assert_held(&mut s, c, other, "is locked against moving left and right");
}

#[test]
fn a_copy_by_a_tab_passes_a_move_lock_and_keeps_it() {
    let (mut s, _, a, _, other) = a_group();
    lock(&mut s, a, "LockMoveX", "1");
    let [copy] = ids_of(&run(&mut s, "shape.transfer_page", json!({"page": 1, "to": other, "ids": [a], "copy": true})))[..] else {
        panic!("one copy")
    };
    assert!((number(&s, other, copy, "LockMoveX") - 1.0).abs() < 1.0e-9, "the copy keeps the lock");
    check_session(&s).unwrap();
}

#[test]
fn a_locked_member_goes_with_its_group() {
    let (mut s, group, a, _, other) = a_group();
    lock(&mut s, a, "LockMoveX", "1");
    run(&mut s, "shape.transfer_page", json!({"page": 1, "to": other, "ids": [group]}));
    assert!(doc(&s).page(1).unwrap().shapes.is_empty());
    check_session(&s).unwrap();
}

#[test]
fn a_locked_shape_goes_to_a_sub_process_page() {
    // Create from Selection asks the locks that keep a shape on its page, not the move locks.
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 5.0);
    let b = drop_shape(&mut s, "rectangle", 5.0, 5.0);
    lock(&mut s, a, "LockMoveX", "1");
    run(&mut s, "process.move_to_subprocess", json!({"ids": [a, b]}));
    check_session(&s).unwrap();
}

#[test]
fn a_shape_dropped_on_a_tab_over_a_container_becomes_its_member() {
    for copy in [false, true] {
        let mut s = blank_session();
        let a = drop_shape(&mut s, "rectangle", 4.0, 5.0);
        let other = new_page(&mut s);
        let c = id_of(&run(&mut s, "container.add", json!({"page": other, "x": 4.0, "y": 5.0, "width": 4.0, "height": 3.0})));
        let place = middle(&s, 1, a);
        let [made] = ids_of(&run(&mut s, "shape.transfer_page", json!({"page": 1, "to": other, "ids": [a], "copy": copy})))[..] else {
            panic!("one shape")
        };
        assert_eq!(holders(&mut s, other, made), [c], "copy {copy}");
        let now = middle(&s, other, made);
        assert!((now.0 - place.0).abs() < 1.0e-6 && (now.1 - place.1).abs() < 1.0e-6, "the place is unchanged: {now:?} and {place:?}");
        check_session(&s).unwrap();
    }
}

#[test]
fn a_shape_dropped_on_a_tab_over_a_lane_becomes_its_member() {
    let mut s = blank_session();
    let other = new_page(&mut s);
    let made = run(&mut s, "swimlane.create", json!({"page": other, "x": 1.0, "y": 8.0, "lanes": 2, "phases": 1}));
    let lane = u32::try_from(made["lanes"][0].as_u64().unwrap()).unwrap();
    let at = middle(&s, other, lane);
    let a = drop_shape(&mut s, "rectangle", at.0, at.1);
    let [dropped] = ids_of(&run(&mut s, "shape.transfer_page", json!({"page": 1, "to": other, "ids": [a]})))[..] else { panic!("one shape") };
    assert!(holders(&mut s, other, dropped).contains(&lane), "a member of the lane {lane}");
    check_session(&s).unwrap();
}
