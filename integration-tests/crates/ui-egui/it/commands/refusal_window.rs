//! A refusal in the window says the reason, not the name of a command: with shapes that are locked, a page that is gone and a layer name that is taken, the status bar and the
//! dialogs name no command and no step of a batch, and a program is still answered with the name.

use diacraft_doc::{CellAddr, CellEdit, Owner, SheetRef, Value, WriteOrigin};
use egui::{Key, Modifiers, Shape};
use serde_json::json;

use crate::dialogs::page_setup::page_setup_rest::{drawing_in, open_tab, type_into};
use crate::edit::text::editing::{drag_with, edit_window, edit_window_on, key, type_text};
use crate::files::saving::ctrl;
use crate::panes::panes::{open, type_in};
use crate::support::{Rest, Window, call, controlled, press, run_command};

/// A case of [`no_refusal_in_the_window_names_a_command`]: what a person does, and what does it and gives the words that answer.
type Case = (&'static str, fn() -> String);

/// A drawing with two rectangles, 2 by 1 inch, at (3, 5) and (7, 5), the first `locked` of them holding 1 in each of the lock cells `cells`.
fn locked_session(cells: &[&str], locked: usize) -> (diacraft_engine::Session, [u32; 2]) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let ids = [3.0, 7.0].map(|x| {
        let made = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 5.0})).unwrap();
        let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
        s.execute("sheet.set_cell", &json!({"id": id, "page": 1, "cell": "Width", "formula": "2 in"})).unwrap();
        s.execute("sheet.set_cell", &json!({"id": id, "page": 1, "cell": "Height", "formula": "1 in"})).unwrap();
        id
    });
    let cells: Vec<String> = cells.iter().map(|c| (*c).to_owned()).collect();
    s.edit("test: the lock cells", move |d| {
        for id in ids.iter().take(locked) {
            let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), *id).unwrap());
            for cell in &cells {
                d.write_cell(&sheet, &CellAddr::direct(cell), CellEdit::Value(Value::from_text("1")), WriteOrigin::Drawing).unwrap();
            }
        }
        Ok(())
    })
    .unwrap();
    (s, ids)
}

/// A window at 100% on [`locked_session`] with the first `selected` of its shapes selected.
fn locked_window(cells: &[&str], locked: usize, selected: usize) -> Window {
    let (s, ids) = locked_session(cells, locked);
    let mut w = edit_window_on(s, [1280.0, 900.0]);
    run_command(&mut w, "edit.select", json!({"ids": ids.iter().take(selected).collect::<Vec<_>>()}));
    w.rest();
    w
}

fn notice(w: &Window) -> String {
    w.state().notice().unwrap_or_default().to_owned()
}

/// Every text the last frame drew.
fn painted(w: &Window) -> Vec<String> {
    fn walk(shape: &Shape, into: &mut Vec<String>) {
        match shape {
            Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, into)),
            Shape::Text(text) => into.push(text.galley.text().to_owned()),
            _ => {}
        }
    }
    let mut found = Vec::new();
    w.output().shapes.iter().for_each(|clipped| walk(&clipped.shape, &mut found));
    found
}

/// The texts drawn after `press_on` was pressed that were not drawn before it: what the dialog said of the press.
fn said_on_press(w: &mut Window, press_on: &str) -> String {
    let before = painted(w);
    press(w, press_on);
    w.rest();
    painted(w).into_iter().filter(|text| !before.contains(text)).collect::<Vec<_>>().join(" ")
}

fn a_drag_of_a_locked_shape() -> String {
    let mut w = locked_window(&["LockMoveX", "LockMoveY"], 2, 1);
    drag_with(&mut w, (3.0, 5.0), (4.5, 3.5), Modifiers::NONE);
    notice(&w)
}

/// The box round both shapes stands 15.6 points outside them, and its handle is 36 points above its top side, at 96 points to an inch. One shape is locked against
/// turning, so the handle is there.
fn a_turn_by_the_handle() -> String {
    let mut w = locked_window(&["LockRotate"], 1, 2);
    drag_with(&mut w, (5.0, 5.5 + (15.6 + 36.0) / 96.0), (6.0, 5.5), Modifiers::NONE);
    notice(&w)
}

/// A new width typed in Size & Position with `selected` locked shapes selected: with two it is a batch.
fn a_width_in_size_and_position(selected: usize) -> String {
    let mut w = locked_window(&["LockWidth"], 2, selected);
    open(&mut w, "size_position");
    w.rest();
    type_in(&mut w, "pane.size.width", "3");
    let under = w.state().pane_field_refusal("pane.size.width").unwrap_or_default().to_owned();
    format!("{} {under}", notice(&w)).trim().to_owned()
}

fn a_width_of_one_shape() -> String {
    a_width_in_size_and_position(1)
}

fn a_width_of_two_shapes() -> String {
    a_width_in_size_and_position(2)
}

fn page_setup_with_a_width_that_is_no_length() -> String {
    let mut w = drawing_in("metric");
    open_tab(&mut w, "Page Size");
    press(&mut w, "pagesetup.size.custom");
    w.rest();
    type_into(&mut w, "pagesetup.size.width", "abc");
    w.rest();
    said_on_press(&mut w, "pagesetup.ok")
}

fn page_setup_on_a_page_that_is_gone() -> String {
    let mut w = drawing_in("metric");
    run_command(&mut w, "page.add", json!({"name": "Second"}));
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Size", "page": 2}));
    press(&mut w, "pagesetup.size.preset");
    press(&mut w, "pagesetup.size.a3");
    w.state_mut().execute("page.delete", &json!({"id": 2})).unwrap();
    w.rest();
    said_on_press(&mut w, "pagesetup.ok")
}

fn a_new_layer_with_a_name_that_is_there() -> String {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "layer.add", json!({"name": "Old"}));
    run_command(&mut w, "window.layerProperties", json!({}));
    press(&mut w, "layers.new");
    w.rest();
    type_text(&mut w, "Old");
    press(&mut w, "new_layer.ok");
    w.rest();
    w.state().layers_dialog_error().unwrap_or_default().to_owned()
}

/// Layer Properties sends what it changed as one command, which names the list and the place of the change it refused.
fn layer_properties_ok_with_a_name_that_is_there() -> String {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "layer.add", json!({"name": "Old"}));
    run_command(&mut w, "layer.add", json!({"name": "Two"}));
    run_command(&mut w, "window.layerProperties", json!({}));
    press(&mut w, "layers.row.1.name");
    press(&mut w, "layers.rename");
    w.rest();
    key(&mut w, Key::A, ctrl());
    type_text(&mut w, "Old");
    press(&mut w, "layers.ok");
    w.rest();
    w.state().layers_dialog_error().unwrap_or_default().to_owned()
}

/// Whether `words` hold the name of a command (a dot between two words that begin with a small letter) or the step of a batch.
fn names_a_command(words: &str) -> bool {
    let small = |part: Option<&str>| part.is_some_and(|p| p.starts_with(|c: char| c.is_ascii_lowercase()));
    words.contains("batch")
        || words.split(|c: char| !(c.is_ascii_alphabetic() || c == '.' || c == '_')).any(|word| {
            let mut parts = word.split('.');
            small(parts.next()) && small(parts.next())
        })
}

#[test]
fn the_check_tells_a_command_from_a_sentence() {
    for words in ["`shape.move_by` failed: x", "command `window.pageSetup` is not available", "batch step 0 failed"] {
        assert!(names_a_command(words), "{words}");
    }
    for words in ["The page is locked.", "Drawing1.vsdx was not saved.", "A width of 2.5 in. Try again."] {
        assert!(!names_a_command(words), "{words}");
    }
}

#[test]
fn no_refusal_in_the_window_names_a_command() {
    let cases: [Case; 8] = [
        ("a drag of a locked shape", a_drag_of_a_locked_shape),
        ("a turn by the handle", a_turn_by_the_handle),
        ("a width of one locked shape", a_width_of_one_shape),
        ("a width of two locked shapes", a_width_of_two_shapes),
        ("Page Setup's OK with a width that is no length", page_setup_with_a_width_that_is_no_length),
        ("Page Setup's OK on a page that is gone", page_setup_on_a_page_that_is_gone),
        ("a new layer with a name that is there", a_new_layer_with_a_name_that_is_there),
        ("Layer Properties' OK with a name that is there", layer_properties_ok_with_a_name_that_is_there),
    ];
    let mut wrong = Vec::new();
    for (what, words_of) in cases {
        let words = words_of();
        if words.is_empty() || names_a_command(&words) {
            wrong.push(format!("{what}: {words:?}"));
        }
    }
    assert!(wrong.is_empty(), "these said nothing, or named a command: {wrong:#?}");
}

#[test]
fn a_program_is_still_answered_with_the_name_of_the_command() {
    let (mut w, tx) = controlled();
    let mut run = |command: &str, params: serde_json::Value| call(&mut w, &tx, "engine.execute", json!({"command": command, "params": params}));
    let held = run("window.layerProperties", json!({})).unwrap_err();
    assert!(held.contains("window.layerProperties"), "{held}");
    run("file.new", json!({})).unwrap();
    run("layer.add", json!({"name": "Old"})).unwrap();
    let refused = run("layer.add", json!({"name": "Old"})).unwrap_err();
    assert!(refused.contains("layer.add"), "{refused}");
}
