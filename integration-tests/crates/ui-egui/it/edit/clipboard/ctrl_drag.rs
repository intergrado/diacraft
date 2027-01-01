//! The copy key is read on the way and at the release: Ctrl (Command) on the way makes a copy when the button comes up,
//! and letting it go before the button makes a move. The pointer, the preview, the state a program reads and the one
//! step the release sends follow the key in each frame.

use egui::{CursorIcon, Modifiers, vec2};
use serde_json::{Value, json};

use crate::edit::clipboard::clipboard::three;
use crate::edit::text::editing::{at, click_at, edit_window, frame_of, hold, key, shape_ids};
use crate::support::{Rest, Window, button, drawing_window, move_to, run_command};

const CTRL: Modifiers = Modifiers::COMMAND;

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn centre_of(w: &Window, id: u32) -> (f64, f64) {
    let (x, y, width, height) = frame_of(w, id);
    (x + width / 2.0, y + height / 2.0)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

fn undo_len(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn undo_label(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

fn cursor(w: &Window) -> CursorIcon {
    w.output().platform_output.cursor_icon
}

fn drag_copy(w: &Window) -> Value {
    w.state().window_state()["drag"]["copy"].clone()
}

fn undo(w: &mut Window) {
    key(w, egui::Key::Z, CTRL);
}

fn made(w: &mut Window, id: &str, params: Value) -> u32 {
    let answer = w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"));
    w.rest();
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn connects(w: &Window) -> Vec<(u32, u32)> {
    let page = w.state().session().document().unwrap().pages.get(0).unwrap();
    page.connects.iter().map(|c| (c.from_sheet, c.to_sheet)).collect()
}

fn shapes_on(w: &Window, page: u32) -> Vec<u32> {
    w.state().session().document().unwrap().page(page).unwrap().shapes.iter().map(|s| s.id).collect()
}

/// A drag from `from` to `to` on the page with `press` held at the press, a key change at the steps named in `changes`, and
/// `release` held when the button comes up. Each key change gets a frame of its own, as a hand makes it.
fn drag_with_keys(w: &mut Window, from: (f64, f64), to: (f64, f64), press: Modifiers, changes: &[(usize, Modifiers)], release: Modifiers) {
    let (from, to) = (at(w, from.0, from.1), at(w, to.0, to.1));
    for _ in 0..3 {
        move_to(w, from);
    }
    hold(w, press);
    button(w, from, true);
    let mut now = press;
    for step in 1..=5 {
        move_to(w, from + (to - from) * (step as f32 / 5.0));
        for &(at_step, mods) in changes {
            if at_step == step {
                hold(w, mods);
                now = mods;
            }
        }
    }
    if now != release {
        hold(w, release);
    }
    button(w, to, false);
    hold(w, Modifiers::NONE);
    w.rest();
}

fn assert_copied(w: &Window, ids: &[u32], to: (f64, f64)) {
    let after = shape_ids(w);
    assert_eq!(after.len(), ids.len() + 1, "a copy was made: {after:?}");
    assert_eq!(centre_of(w, ids[0]), (3.0, 6.0), "the original did not move");
    let copy = *after.last().unwrap();
    let (x, y) = centre_of(w, copy);
    assert!(near(x, to.0) && near(y, to.1), "the copy lands where the drag went: ({x}, {y})");
    assert_eq!(w.state().selection(), [copy], "the copy is selected");
}

fn assert_moved(w: &Window, ids: &[u32], to: (f64, f64)) {
    assert_eq!(shape_ids(w), ids, "no copy: the shape moved");
    let (x, y) = centre_of(w, ids[0]);
    assert!(near(x, to.0) && near(y, to.1), "the shape moved to the release: ({x}, {y})");
    assert_eq!(w.state().selection(), &ids[..1], "the shape stays selected");
}

/// A press without a key and the button let go without it: a move.
#[test]
fn a_drag_without_ctrl_at_press_or_release_moves() {
    let (mut w, ids) = three();
    let steps = undo_len(&w);
    drag_with_keys(&mut w, (3.0, 6.0), (4.5, 5.0), Modifiers::NONE, &[], Modifiers::NONE);
    assert_moved(&w, &ids, (4.5, 5.0));
    assert_eq!(undo_len(&w), steps + 1, "one undo step");
    undo(&mut w);
    assert_eq!(shape_ids(&w), ids);
    assert_eq!(centre_of(&w, ids[0]), (3.0, 6.0), "the undo puts the shape back");
}

/// A press without a key, then Ctrl held before the button comes up: a copy, the original staying where it was.
#[test]
fn a_drag_without_ctrl_at_press_and_ctrl_at_release_copies() {
    let (mut w, ids) = three();
    drag_with_keys(&mut w, (3.0, 6.0), (4.5, 5.0), Modifiers::NONE, &[(3, CTRL)], CTRL);
    assert_copied(&w, &ids, (4.5, 5.0));
}

/// A press with Ctrl held, then Ctrl let go before the button comes up: a move.
#[test]
fn a_drag_with_ctrl_at_press_and_without_it_at_release_moves() {
    let (mut w, ids) = three();
    drag_with_keys(&mut w, (3.0, 6.0), (4.5, 5.0), CTRL, &[(3, Modifiers::NONE)], Modifiers::NONE);
    assert_moved(&w, &ids, (4.5, 5.0));
}

/// A press with Ctrl held and the button let go with Ctrl still held: a copy.
#[test]
fn a_drag_with_ctrl_at_press_and_release_copies() {
    let (mut w, ids) = three();
    drag_with_keys(&mut w, (3.0, 6.0), (4.5, 5.0), CTRL, &[], CTRL);
    assert_copied(&w, &ids, (4.5, 5.0));
}

/// A press with Ctrl on a shape that is not selected, and Ctrl let go on the way: that shape moves and is selected afterwards,
/// as after a drag without Ctrl.
#[test]
fn a_ctrl_press_on_an_unselected_shape_that_loses_ctrl_moves_and_selects_it() {
    let (mut w, ids) = three();
    drag_with_keys(&mut w, (7.0, 6.0), (8.5, 5.0), CTRL, &[(3, Modifiers::NONE)], Modifiers::NONE);
    assert_eq!(shape_ids(&w), ids, "only the diamond moved, and nothing was copied");
    assert_eq!(w.state().selection(), &ids[1..2], "the moved shape is selected");
    let (x, y) = centre_of(&w, ids[1]);
    assert!(near(x, 8.5) && near(y, 5.0), "the diamond moved to the release: ({x}, {y})");
    assert_eq!(centre_of(&w, ids[0]), (3.0, 6.0), "the rectangle that was selected before did not move");
}

/// The key changed twice on the way follows its last state: pressed and let go again before the button moves, and pressed
/// again before the button copies. The pointer and the state for programs change with it each time.
#[test]
fn the_key_changed_twice_follows_its_last_state() {
    let (mut w, ids) = three();
    let from = at(&w, 3.0, 6.0);
    let to = at(&w, 4.5, 5.0);
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    move_to(&mut w, from + (to - from) * 0.4);
    hold(&mut w, CTRL);
    assert_eq!(cursor(&w), CursorIcon::Copy, "Ctrl on the way shows the copy pointer");
    assert_eq!(drag_copy(&w), json!(true), "and the state for programs says copy");
    move_to(&mut w, from + (to - from) * 0.7);
    hold(&mut w, Modifiers::NONE);
    assert_eq!(cursor(&w), CursorIcon::Move, "Ctrl let go again shows the move pointer");
    assert_eq!(drag_copy(&w), json!(false), "and the state for programs says move");
    move_to(&mut w, to);
    button(&mut w, to, false);
    w.rest();
    assert_moved(&w, &ids, (4.5, 5.0));

    let (mut w, ids) = three();
    let from = at(&w, 3.0, 6.0);
    let to = at(&w, 4.5, 5.0);
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    hold(&mut w, CTRL);
    button(&mut w, from, true);
    move_to(&mut w, from + (to - from) * 0.4);
    hold(&mut w, Modifiers::NONE);
    assert_eq!(cursor(&w), CursorIcon::Move, "Ctrl let go shows the move pointer");
    assert_eq!(drag_copy(&w), json!(false), "and the state for programs says move");
    move_to(&mut w, from + (to - from) * 0.7);
    hold(&mut w, CTRL);
    assert_eq!(cursor(&w), CursorIcon::Copy, "Ctrl pressed again shows the copy pointer");
    assert_eq!(drag_copy(&w), json!(true), "and the state for programs says copy");
    move_to(&mut w, to);
    button(&mut w, to, false);
    hold(&mut w, Modifiers::NONE);
    w.rest();
    assert_copied(&w, &ids, (4.5, 5.0));
}

/// A shape off the grid, dragged to just past its own right edge: the landing snaps to what is there when the key changes with
/// the pointer at rest. Ctrl pressed there copies at once, with no pointer movement.
#[test]
fn ctrl_pressed_with_the_pointer_at_rest_relands_and_copies_at_release() {
    let mut w = edit_window([1280.0, 900.0]);
    let page = page_id(&w);
    let original = made(&mut w, "shape.drop", json!({"master": "rectangle", "page": page, "x": 7.1, "y": 4.0}));
    click_at(&mut w, 7.1, 4.0);
    assert_eq!(w.state().selection(), [original]);
    let (from, to) = (at(&w, 7.1, 4.0), at(&w, 8.63, 4.0));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    for step in 1..=5 {
        move_to(&mut w, from + (to - from) * (step as f32 / 5.0));
    }
    let before = w.state().drag_preview().unwrap().delta.unwrap();
    hold(&mut w, CTRL);
    let after = w.state().drag_preview().unwrap().delta.unwrap();
    assert_ne!(after, before, "Ctrl changed at rest works the landing out anew: {before:?} -> {after:?}");
    assert_eq!(cursor(&w), CursorIcon::Copy, "the pointer is the copy pointer at once");
    assert_eq!(drag_copy(&w), json!(true), "the state for programs says copy at once");
    button(&mut w, to, false);
    hold(&mut w, Modifiers::NONE);
    w.rest();
    assert_eq!(shape_ids(&w).len(), 2, "a copy was made");
    let copy = *shape_ids(&w).last().unwrap();
    let (left, _, _, _) = frame_of(&w, copy);
    assert!(near(left, 7.85), "the copy snaps against its original at the release: {left}");
    assert!(near(frame_of(&w, original).0, 6.35), "the original stayed");
    assert_eq!(w.state().selection(), [copy]);
}

/// The same other way: Ctrl let go with the pointer at rest works the landing out anew as a move, and the release moves the
/// shape with no copy.
#[test]
fn ctrl_released_with_the_pointer_at_rest_relands_and_moves_at_release() {
    let mut w = edit_window([1280.0, 900.0]);
    let page = page_id(&w);
    let original = made(&mut w, "shape.drop", json!({"master": "rectangle", "page": page, "x": 7.1, "y": 4.0}));
    click_at(&mut w, 7.1, 4.0);
    let (from, to) = (at(&w, 7.1, 4.0), at(&w, 8.63, 4.0));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    hold(&mut w, CTRL);
    button(&mut w, from, true);
    for step in 1..=5 {
        move_to(&mut w, from + (to - from) * (step as f32 / 5.0));
    }
    let before = w.state().drag_preview().unwrap().delta.unwrap();
    hold(&mut w, Modifiers::NONE);
    let after = w.state().drag_preview().unwrap().delta.unwrap();
    assert_ne!(after, before, "Ctrl let go at rest works the landing out anew: {before:?} -> {after:?}");
    assert_eq!(cursor(&w), CursorIcon::Move, "the pointer is the move pointer at once");
    assert_eq!(drag_copy(&w), json!(false), "the state for programs says move at once");
    button(&mut w, to, false);
    w.rest();
    assert_eq!(shape_ids(&w), [original], "no copy: the shape moved");
    assert!(!near(frame_of(&w, original).0, 6.35), "the original moved");
}

/// A group copied or moved by the key at the release: its members go with it, and none is left behind.
#[test]
fn a_group_copies_or_moves_with_the_key_at_the_release() {
    let (mut w, ids) = three();
    let page = page_id(&w);
    let group = made(&mut w, "shape.group", json!({"ids": [ids[0], ids[1]], "page": page}));
    run_command(&mut w, "edit.select", json!({"ids": [group]}));
    let before = shape_ids(&w);
    // A member's frame is given in its group's own.
    let stood = [group, ids[0], ids[1]].map(|id| centre_of(&w, id));
    drag_with_keys(&mut w, (3.0, 6.0), (4.5, 5.0), Modifiers::NONE, &[(3, CTRL)], CTRL);
    let after = shape_ids(&w);
    assert_eq!(after.len(), before.len() + 1, "the group was copied: {before:?} -> {after:?}");
    assert!(after.contains(&group), "the original group stays");
    assert_eq!([group, ids[0], ids[1]].map(|id| centre_of(&w, id)), stood, "the group and its members stay");
    let copied = *w.state().selection().first().unwrap();
    assert_ne!(copied, group, "the copied group is selected");
    assert_eq!(undo_label(&w).as_deref(), Some("Duplicate"));

    let (mut w, ids) = three();
    let page = page_id(&w);
    let group = made(&mut w, "shape.group", json!({"ids": [ids[0], ids[1]], "page": page}));
    run_command(&mut w, "edit.select", json!({"ids": [group]}));
    let before = shape_ids(&w);
    drag_with_keys(&mut w, (3.0, 6.0), (4.5, 5.0), CTRL, &[(3, Modifiers::NONE)], Modifiers::NONE);
    assert_eq!(shape_ids(&w), before, "no group was copied: the group moved");
    let (x, y) = centre_of(&w, group);
    assert!(near(x, stood[0].0 + 1.5) && near(y, stood[0].1 - 1.0), "the group moved: ({x}, {y}) from {:?}", stood[0]);
    assert_eq!([ids[0], ids[1]].map(|id| centre_of(&w, id)), stood[1..], "its members with it, where they were in it");
}

/// A connector glued at both ends, selected with its shapes: a copy at the release copies the connector and glues it to the
/// copied shapes; a move at the release leaves the connector glued to the original shapes and makes no copy.
#[test]
fn a_glued_connector_copies_or_moves_with_the_key_at_the_release() {
    let (mut w, ids) = three();
    let page = page_id(&w);
    let connector = made(&mut w, "connector.add", json!({"from": {"id": ids[0]}, "to": {"id": ids[1]}, "page": page}));
    let before = shape_ids(&w);
    run_command(&mut w, "edit.select", json!({"ids": [ids[0], ids[1], connector]}));
    drag_with_keys(&mut w, (3.0, 6.0), (4.5, 5.0), Modifiers::NONE, &[(3, CTRL)], CTRL);
    let after = shape_ids(&w);
    assert_eq!(after.len(), before.len() + 3, "the two shapes and their connector were copied: {before:?} -> {after:?}");
    let added: Vec<u32> = after.iter().copied().filter(|id| !before.contains(id)).collect();
    let joins = connects(&w);
    assert_eq!(joins.len(), 4, "each connector is glued to its two shapes: {joins:?}");
    let copied_connector = added.iter().copied().find(|id| joins.iter().any(|(from, _)| from == id)).expect("a copied connector");
    let glued: Vec<u32> = joins.iter().filter(|(from, _)| *from == copied_connector).map(|(_, to)| *to).collect();
    assert_eq!(glued.len(), 2, "the copied connector has both ends: {joins:?}");
    assert!(glued.iter().all(|id| added.contains(id)), "its ends are glued to the copied shapes: {joins:?}");
    assert_eq!(centre_of(&w, ids[0]), (3.0, 6.0), "the originals stay");

    let (mut w, ids) = three();
    let page = page_id(&w);
    let connector = made(&mut w, "connector.add", json!({"from": {"id": ids[0]}, "to": {"id": ids[1]}, "page": page}));
    let before = shape_ids(&w);
    run_command(&mut w, "edit.select", json!({"ids": [ids[0], ids[1], connector]}));
    drag_with_keys(&mut w, (3.0, 6.0), (4.5, 5.0), CTRL, &[(3, Modifiers::NONE)], Modifiers::NONE);
    assert_eq!(shape_ids(&w), before, "no copy: the shapes moved and their connector stayed glued to them");
    assert_eq!(connects(&w).len(), 2, "no new glue: {:?}", connects(&w));
    let (x0, y0) = centre_of(&w, ids[0]);
    let (x1, y1) = centre_of(&w, ids[1]);
    assert!(near(x0, 4.5) && near(y0, 5.0) && near(x1, 8.5) && near(y1, 5.0), "both shapes moved: ({x0}, {y0}) and ({x1}, {y1})");
}

/// Several shapes selected: Ctrl at the release copies them all, and Ctrl let go before the button moves them all.
#[test]
fn several_shapes_copy_or_move_with_the_key_at_the_release() {
    let (mut w, ids) = three();
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    drag_with_keys(&mut w, (3.0, 6.0), (4.5, 5.0), Modifiers::NONE, &[(3, CTRL)], CTRL);
    let after = shape_ids(&w);
    assert_eq!(after.len(), ids.len() * 2, "all three shapes were copied: {after:?}");
    assert_eq!(w.state().selection().len(), 3, "all three copies are selected");
    assert!(w.state().selection().iter().all(|id| !ids.contains(id)), "the copies are the new shapes");
    for (id, at0) in ids.iter().zip([(3.0, 6.0), (7.0, 6.0), (5.0, 3.0)]) {
        assert_eq!(centre_of(&w, *id), at0, "the original stayed");
    }
    assert_eq!(undo_label(&w).as_deref(), Some("Duplicate"));
    undo(&mut w);
    assert_eq!(shape_ids(&w), ids, "one undo puts the page back");

    let (mut w, ids) = three();
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    drag_with_keys(&mut w, (3.0, 6.0), (4.5, 5.0), CTRL, &[(3, Modifiers::NONE)], Modifiers::NONE);
    assert_eq!(shape_ids(&w), ids, "no copy: all three moved");
    for (id, want) in ids.iter().zip([(4.5, 5.0), (8.5, 5.0), (6.5, 2.0)]) {
        let (x, y) = centre_of(&w, *id);
        assert!(near(x, want.0) && near(y, want.1), "shape {id} moved to ({x}, {y}), wanted {want:?}");
    }
}

/// A shape dragged onto another page's tab with Ctrl pressed there copies to that page; the original stays on its page.
#[test]
fn a_shape_dragged_to_a_page_tab_with_ctrl_pressed_there_copies() {
    let mut w = drawing_window([1280.0, 720.0]);
    run_command(&mut w, "page.add", json!({"name": "Destination"}));
    run_command(&mut w, "page.size", json!({"page": 2, "width": 4, "height": 4}));
    run_command(&mut w, "shape.drop", json!({"page": 1, "master": "rectangle", "x": 2, "y": 2}));
    run_command(&mut w, "page.select", json!({"id": 1}));
    let original = shapes_on(&w, 1);
    let from = w.state().screen_point_at((2.0, 2.0)).unwrap();
    let tab = w.state().element("page-tab.2").unwrap().rect.center();
    move_to(&mut w, from);
    button(&mut w, from, true);
    move_to(&mut w, from + vec2(0.0, 20.0));
    move_to(&mut w, tab);
    hold(&mut w, CTRL);
    button(&mut w, tab, false);
    hold(&mut w, Modifiers::NONE);
    w.rest();
    assert_eq!(shapes_on(&w, 1), original, "the original stays on page 1");
    let copies = shapes_on(&w, 2);
    assert_eq!(copies.len(), 1, "a copy arrived on page 2");
    assert_eq!(w.state().window_state()["page"], 2, "page 2 is shown");
    assert_eq!(w.state().selection(), copies.as_slice(), "the copy is selected there");
    assert_eq!(undo_label(&w).as_deref(), Some("Copy Shapes to Page"));
}

/// The same other way: Ctrl held at the press and let go on the tab moves the shape to that page, leaving nothing behind.
#[test]
fn ctrl_released_on_a_page_tab_moves_the_shape() {
    let mut w = drawing_window([1280.0, 720.0]);
    run_command(&mut w, "page.add", json!({"name": "Destination"}));
    run_command(&mut w, "page.size", json!({"page": 2, "width": 4, "height": 4}));
    run_command(&mut w, "shape.drop", json!({"page": 1, "master": "rectangle", "x": 2, "y": 2}));
    run_command(&mut w, "page.select", json!({"id": 1}));
    let from = w.state().screen_point_at((2.0, 2.0)).unwrap();
    let tab = w.state().element("page-tab.2").unwrap().rect.center();
    move_to(&mut w, from);
    hold(&mut w, CTRL);
    button(&mut w, from, true);
    move_to(&mut w, from + vec2(0.0, 20.0));
    move_to(&mut w, tab);
    hold(&mut w, Modifiers::NONE);
    button(&mut w, tab, false);
    hold(&mut w, Modifiers::NONE);
    w.rest();
    assert!(shapes_on(&w, 1).is_empty(), "no original stays on page 1");
    assert_eq!(shapes_on(&w, 2).len(), 1, "the shape moved to page 2");
    assert_eq!(undo_label(&w).as_deref(), Some("Move Shapes to Page"));
}

/// One undo takes back a copy or a move decided at the release, with the name of today for each.
#[test]
fn one_undo_takes_back_the_step_the_release_decided() {
    let (mut w, ids) = three();
    let steps = undo_len(&w);
    drag_with_keys(&mut w, (3.0, 6.0), (4.5, 5.0), Modifiers::NONE, &[(3, CTRL)], CTRL);
    assert_eq!(undo_len(&w), steps + 1, "a copy is one undo step");
    assert_eq!(undo_label(&w).as_deref(), Some("Duplicate"), "the name of today for a copy");
    undo(&mut w);
    assert_eq!(shape_ids(&w), ids, "one undo takes the copy away");
    assert_eq!(centre_of(&w, ids[0]), (3.0, 6.0));

    let (mut w, ids) = three();
    let steps = undo_len(&w);
    drag_with_keys(&mut w, (3.0, 6.0), (4.5, 5.0), CTRL, &[(3, Modifiers::NONE)], Modifiers::NONE);
    assert_eq!(undo_len(&w), steps + 1, "a move is one undo step");
    assert_eq!(undo_label(&w).as_deref(), Some("Move Object"), "the name of a move");
    undo(&mut w);
    assert_eq!(shape_ids(&w), ids);
    assert_eq!(centre_of(&w, ids[0]), (3.0, 6.0), "one undo puts the moved shape back");
}

/// A drag that ends where it began copies nothing, with Ctrl held at the press or pressed on the way.
#[test]
fn a_drag_that_ends_where_it_began_copies_nothing_with_ctrl() {
    for press in [Modifiers::NONE, CTRL] {
        let (mut w, ids) = three();
        let revision = w.state().session().revision();
        let steps = undo_len(&w);
        let from = at(&w, 3.0, 6.0);
        let away = at(&w, 4.5, 5.0);
        for _ in 0..3 {
            move_to(&mut w, from);
        }
        hold(&mut w, press);
        button(&mut w, from, true);
        move_to(&mut w, away);
        if press == Modifiers::NONE {
            hold(&mut w, CTRL);
        }
        move_to(&mut w, from);
        button(&mut w, from, false);
        hold(&mut w, Modifiers::NONE);
        w.rest();
        assert_eq!(shape_ids(&w), ids, "nothing was copied");
        assert_eq!(w.state().session().revision(), revision, "no command was sent");
        assert_eq!(undo_len(&w), steps, "no undo step");
        assert_eq!(centre_of(&w, ids[0]), (3.0, 6.0), "the shape is where it began");
    }
}

/// Escape drops the drag whatever key is held, and lets the button come up with nothing sent.
#[test]
fn escape_cancels_a_drag_at_any_key() {
    for press in [Modifiers::NONE, CTRL] {
        let (mut w, ids) = three();
        let revision = w.state().session().revision();
        let from = at(&w, 3.0, 6.0);
        let to = at(&w, 4.5, 5.0);
        for _ in 0..3 {
            move_to(&mut w, from);
        }
        hold(&mut w, press);
        button(&mut w, from, true);
        move_to(&mut w, to);
        hold(&mut w, if press == CTRL { Modifiers::NONE } else { CTRL });
        assert!(w.state().drag_preview().is_some(), "the drag is on");
        key(&mut w, egui::Key::Escape, Modifiers::NONE);
        assert!(w.state().drag_preview().is_none(), "Escape dropped the drag");
        button(&mut w, to, false);
        hold(&mut w, Modifiers::NONE);
        w.rest();
        assert_eq!(shape_ids(&w), ids, "no copy or move was sent");
        assert_eq!(w.state().session().revision(), revision, "nothing was sent");
        assert_eq!(centre_of(&w, ids[0]), (3.0, 6.0));
    }
}
