//! The commands that act on the shape whose text is edited and keep its editor open, and Ctrl+Z in an editor nothing was typed in:
//! what was typed goes first, the command makes its own step, and the editor stands where it was.

use std::f64::consts::FRAC_PI_2;

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::draw::text_view;
use egui::{Key, Modifiers};
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window, key, legacy_drop, shape_ids, type_text};
use crate::ribbon::keytips::{WIDE, alt_tap, linux_window, typed};
use crate::support::{Rest, Window, call, controlled, press, run_command};

const CTRL: Modifiers = Modifiers::COMMAND;
const NONE: Modifiers = Modifiers::NONE;

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn editing(w: &Window) -> bool {
    w.state().window_state()["editingText"].as_bool().unwrap()
}

fn text_of(w: &Window, id: u32) -> String {
    text_view(w.state().session().document().unwrap(), page_id(w), id).unwrap().chars
}

fn step(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// The value of the cell `name` of shape `id` of the first page.
fn cell(w: &Window, id: u32, name: &str) -> f64 {
    let doc = w.state().session().document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page_id(w)), id).unwrap());
    Resolver::new(doc).resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

fn set_text(w: &mut Window, id: u32, text: &str) {
    let page = page_id(w);
    run_command(w, "shape.set_text", json!({"id": id, "text": text, "page": page}));
}

/// A rectangle holding "abc" with a second rectangle over its right half, in front. → the two `ID`s, the lower first.
fn a_and_b(w: &mut Window) -> (u32, u32) {
    let a = legacy_drop(w, "rectangle", 3.0, 6.0);
    let b = legacy_drop(w, "rectangle", 3.5, 6.0);
    set_text(w, a, "abc");
    assert_eq!(shape_ids(w), [a, b], "the fixture: the second is in front");
    (a, b)
}

/// The editor of shape `id` open with the caret after its text.
fn open(w: &mut Window, id: u32) {
    w.state_mut().select(&[id]);
    w.rest();
    run_command(w, "window.editText", json!({"id": id}));
    key(w, Key::End, NONE);
}

fn open_on(w: &Window, shape: u32, text: &str, why: &str) {
    assert!(editing(w), "{why}: the editor is open");
    assert_eq!(w.state().edited_text_shape(), Some(shape), "{why}");
    assert_eq!(w.state().edited_text(), Some(text), "{why}");
}

/// Each order command puts its shape in front, in a step of its own name, with the editor open, and one Ctrl+Z gives the order back with the editor still open.
#[test]
fn v16_the_order_commands_act_on_the_shape_whose_text_is_edited_and_keep_the_editor() {
    let rows = [
        ("front", "Bring to Front", true),
        ("forward", "Bring Forward", true),
        ("back", "Send to Back", false),
        ("backward", "Send Backward", false),
    ];
    for (to, label, on_a) in rows {
        let mut w = edit_window([1280.0, 900.0]);
        let (a, b) = a_and_b(&mut w);
        let shape = if on_a { a } else { b };
        let text = if on_a { "abc" } else { "" };
        open(&mut w, shape);
        assert!(w.state().command_enabled("arrange.order").is_ok(), "{to}: live while the text is edited");
        run_command(&mut w, "arrange.order", json!({"to": to}));
        assert_eq!(shape_ids(&w), [b, a], "{to}: A is in front");
        assert_eq!(step(&w).as_deref(), Some(label), "{to}");
        open_on(&w, shape, text, to);
        key(&mut w, Key::Z, CTRL);
        assert_eq!(shape_ids(&w), [a, b], "{to}: one Ctrl+Z");
        open_on(&w, shape, text, to);
        assert_eq!(text_of(&w, a), "abc", "{to}: the text is unchanged");
        assert_eq!(w.state().ui_panics(), 0, "{to}");
    }
}

/// A quarter turn and a flip chosen with the mouse act on the shape, keep the editor open, and one Ctrl+Z takes them back with the editor open.
#[test]
fn v16_the_quarter_turns_and_the_flips_keep_the_editor_open() {
    let rows: [(&str, &str, Value, &str, f64); 4] = [
        ("Rotate Right 90", "arrange.rotate", json!({"by": -90}), "Rotate Shape", -FRAC_PI_2),
        ("Rotate Left 90", "arrange.rotate", json!({"by": 90}), "Rotate Shape", FRAC_PI_2),
        ("Flip Horizontal", "arrange.flip", json!({"axis": "horizontal"}), "Flip Shape", 1.0),
        ("Flip Vertical", "arrange.flip", json!({"axis": "vertical"}), "Flip Shape", 1.0),
    ];
    for (name, command, params, label, after) in rows {
        let mut w = edit_window([1280.0, 900.0]);
        let (a, _) = a_and_b(&mut w);
        let read = match name {
            "Flip Horizontal" => "FlipX",
            "Flip Vertical" => "FlipY",
            _ => "Angle",
        };
        open(&mut w, a);
        run_command(&mut w, command, params);
        assert!((cell(&w, a, read) - after).abs() < 1e-9, "{name}: {read} is {}", cell(&w, a, read));
        assert_eq!(step(&w).as_deref(), Some(label), "{name}");
        open_on(&w, a, "abc", name);
        key(&mut w, Key::Z, CTRL);
        assert!(cell(&w, a, read).abs() < 1e-9, "{name}: one Ctrl+Z");
        open_on(&w, a, "abc", name);
        assert_eq!(w.state().ui_panics(), 0, "{name}");
    }
}

/// What was typed goes first as its own step, the caret stays where it was, and after the command what is typed is the box's own to undo.
#[test]
fn what_was_typed_is_a_step_of_its_own_and_the_caret_stays() {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, b) = a_and_b(&mut w);
    open(&mut w, a);
    type_text(&mut w, "d");
    key(&mut w, Key::ArrowLeft, NONE);
    let was = steps(&w);
    run_command(&mut w, "arrange.order", json!({"to": "front"}));
    assert_eq!(steps(&w), was + 2, "Set Text, then Bring to Front");
    assert_eq!(shape_ids(&w), [b, a]);
    open_on(&w, a, "abcd", "after the command");
    assert_eq!(w.state().edited_text_selection(), Some((3, 3)), "the caret stays");
    // Typed after it opened again, then taken back: the box's own Undo, back to what it opened with and no further.
    type_text(&mut w, "e");
    key(&mut w, Key::Z, CTRL);
    open_on(&w, a, "abcd", "after the box's Undo");
    assert_eq!(steps(&w), was + 2, "the drawing's steps are as they were");
}

/// After typing, Ctrl+Z is the editor's own first; with nothing left of what was typed it takes back the drawing's step, and the editor stays.
#[test]
fn ctrl_z_after_typing_is_the_editors_first() {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, _) = a_and_b(&mut w);
    open(&mut w, a);
    let was = steps(&w);
    type_text(&mut w, "d");
    key(&mut w, Key::Z, CTRL);
    open_on(&w, a, "abc", "the editor's own");
    assert_eq!(steps(&w), was, "no step of the drawing is taken back");
    key(&mut w, Key::Z, CTRL);
    assert_eq!(steps(&w), was - 1, "with nothing typed it takes back the drawing's last step");
    open_on(&w, a, "", "and leaves the editor open with the text as the Undo left it");
}

/// An Undo that takes the edited shape away closes the editor.
#[test]
fn an_undo_that_takes_the_shape_away_closes_the_editor() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    open(&mut w, a);
    assert!(editing(&w), "the fixture");
    key(&mut w, Key::Z, CTRL);
    assert!(shape_ids(&w).is_empty(), "the drop is taken back");
    assert!(!editing(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// With no other shape on the page there is nothing to order: Bring to Front and its three neighbours are grey with the box closed too.
#[test]
fn bring_to_front_is_grey_with_no_other_shape() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    w.state_mut().select(&[a]);
    w.rest();
    assert!(w.state().command_enabled("arrange.order").is_err(), "with the box closed it is grey too");
    assert!(w.state_mut().execute("arrange.order", &json!({"to": "front"})).is_err());
    open(&mut w, a);
    assert!(w.state().command_enabled("arrange.order").is_err());
    assert!(w.state_mut().execute("arrange.order", &json!({"to": "front"})).is_err());
    assert!(editing(&w), "and the box stays open");
    legacy_drop(&mut w, "rectangle", 5.0, 6.0);
    open(&mut w, a);
    assert!(w.state().command_enabled("arrange.order").is_ok(), "with a shape to move past");
}

/// A turn run by KeyTips ends the edit, as their Alt does, and its Undo opens the editor again.
#[test]
fn a_turn_by_keytips_ends_the_edit_and_its_undo_opens_the_editor_again() {
    let mut w = linux_window(WIDE);
    let (a, _) = a_and_b(&mut w);
    open(&mut w, a);
    alt_tap(&mut w);
    typed(&mut w, Key::H, "h");
    typed(&mut w, Key::O, "o");
    typed(&mut w, Key::T, "t");
    typed(&mut w, Key::R, "r");
    assert!((cell(&w, a, "Angle") + FRAC_PI_2).abs() < 1e-9, "the fixture: the shape was turned right");
    assert_eq!(step(&w).as_deref(), Some("Rotate Shape"));
    assert!(!editing(&w), "the edit ended");
    key(&mut w, Key::Z, CTRL);
    assert!(cell(&w, a, "Angle").abs() < 1e-9);
    open_on(&w, a, "abc", "after the Undo");
}

/// A group that sends its text to a member keeps the member's editor open through an order command and its Undo.
#[test]
fn a_member_of_a_group_whose_text_is_edited_keeps_its_editor() {
    let mut w = edit_window([1280.0, 900.0]);
    let other = legacy_drop(&mut w, "rectangle", 8.0, 2.0);
    let members: Vec<u32> = [("Attributes", 6.0), ("Name", 7.0)]
        .into_iter()
        .map(|(text, y)| {
            let id = legacy_drop(&mut w, "rectangle", 4.0, y);
            set_text(&mut w, id, text);
            id
        })
        .collect();
    let page = page_id(&w);
    let answer = w.state_mut().execute("shape.group", &json!({"ids": members, "page": page})).unwrap();
    let group = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    run_command(&mut w, "sheet.set_cell", json!({"id": group, "page": page, "cell": "IsTextEditTarget", "formula": "FALSE"}));
    w.state_mut().select(&[group]);
    w.rest();
    key(&mut w, Key::F2, NONE);
    let member = w.state().edited_text_shape().expect("the box is open on a member");
    assert_eq!(member, members[1]);
    run_command(&mut w, "arrange.order", json!({"to": "back"}));
    assert_eq!(shape_ids(&w), [group, other]);
    open_on(&w, member, "Name", "after Send to Back");
    key(&mut w, Key::Z, CTRL);
    assert_eq!(shape_ids(&w), [other, group]);
    open_on(&w, member, "Name", "after its Undo");
    assert_eq!(w.state().selection(), [group]);
}

/// A box of a pane or of the ribbon that holds the keyboard over the open editor keeps its own Ctrl+Z.
#[test]
fn a_field_of_the_ribbon_keeps_its_own_ctrl_z() {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, _) = a_and_b(&mut w);
    open(&mut w, a);
    let was = steps(&w);
    press(&mut w, "ribbon.Home.Font");
    w.rest();
    assert!(w.state().element("font.filter").is_some(), "the fixture: the font box holds the keyboard");
    key(&mut w, Key::Z, CTRL);
    assert_eq!(steps(&w), was);
    assert!(editing(&w));
}

/// Another command that ends the edit opens the editor again on its Undo: a move of another shape. A change of page makes no step of a command, and its Undo opens none.
#[test]
fn another_command_that_ended_an_edit_opens_the_editor_again_on_its_undo() {
    let mut w = edit_window([1280.0, 900.0]);
    let (a, b) = a_and_b(&mut w);
    open(&mut w, a);
    run_command(&mut w, "shape.move", json!({"ids": [b], "dx": 1.0, "dy": 0.0}));
    assert!(!editing(&w), "the move ends the edit");
    key(&mut w, Key::Z, CTRL);
    open_on(&w, a, "abc", "after the Undo of the move");
    // An order command on another shape is one of those.
    run_command(&mut w, "shape.order", json!({"ids": [b], "to": "back"}));
    assert!(!editing(&w), "it does not act on the shape edited");
    key(&mut w, Key::Z, CTRL);
    open_on(&w, a, "abc", "after the Undo of the order");

    let page = w.state_mut().execute("page.add", &json!({})).unwrap()["id"].as_u64().unwrap();
    open(&mut w, a);
    type_text(&mut w, "d");
    run_command(&mut w, "page.select", json!({"id": page}));
    key(&mut w, Key::Z, CTRL);
    assert!(!editing(&w), "the Undo of Go To Page opens no editor");
}

/// A program's flip of the shape edited keeps the editor open, as the person's does.
#[test]
fn a_programs_flip_of_the_edited_shape_keeps_the_editor_open() {
    let (mut w, tx) = controlled();
    let send = |w: &mut Window, command: &str, params: Value| call(w, &tx, "engine.execute", json!({"command": command, "params": params})).unwrap();
    send(&mut w, "file.new", json!({}));
    let page = page_id(&w);
    let a =
        u32::try_from(send(&mut w, "shape.drop", json!({"master": "rectangle", "page": page, "x": 3.0, "y": 5.0}))["id"].as_u64().unwrap()).unwrap();
    send(&mut w, "shape.set_text", json!({"id": a, "text": "abc", "page": page}));
    open(&mut w, a);
    send(&mut w, "shape.flip", json!({"ids": [a], "axis": "horizontal", "page": page}));
    open_on(&w, a, "abc", "after the program's flip");
    assert!((cell(&w, a, "FlipX") - 1.0).abs() < 1e-9);
    assert_eq!(w.state().ui_panics(), 0);
}
