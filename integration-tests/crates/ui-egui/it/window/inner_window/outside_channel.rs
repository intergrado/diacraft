//! The control channel and a pane outside the program's window (`inner_window/outside/channel.rs`): its controls are listed with the window they are in, take the input that names them,
//! and are in a picture of that window. That a key sent there is kept to the folders granted is tested in `host/automation_roots/later_frames.rs`.

use std::sync::Arc;
use std::sync::mpsc::Sender;

use diacraft_ui_egui::ControlRequest;
use egui::{ColorImage, Pos2, ViewportCommand, pos2};
use serde_json::{Value, json};

use crate::support::pretended_desktop::Desktop;
use crate::support::{Rest, TempDir, Window, call, controlled, send};

const PANE: &str = "size_position";

/// A window that answers a program, with Size & Position in a window of its own beside it.
fn driven() -> (Window, Sender<ControlRequest>, Desktop) {
    let (mut w, tx) = controlled();
    call(&mut w, &tx, "engine.execute", json!({"command": "file.new", "params": {}})).unwrap();
    let desktop = send_out(&mut w, &tx);
    (w, tx, desktop)
}

pub(crate) fn send_out(w: &mut Window, tx: &Sender<ControlRequest>) -> Desktop {
    w.rest();
    let desktop = Desktop::under(w, Some(pos2(100.0, 50.0)));
    let params =
        json!({"command": "window.paneFloat", "params": {"pane": PANE, "outside": true, "x": 1000.0, "y": 20.0, "width": 300.0, "height": 400.0}});
    call(w, tx, "engine.execute", params).unwrap();
    w.rest();
    assert!(desktop.shows(w, PANE));
    desktop
}

/// Lets the window take what is queued for it.
pub(crate) fn take_input(w: &mut Window) {
    for _ in 0..40 {
        w.step();
    }
    assert_eq!(w.state().pending_input(), 0);
    w.rest();
}

fn listed(w: &mut Window, tx: &Sender<ControlRequest>, name: &str) -> Value {
    let list = call(w, tx, "ui.elements", json!({"prefix": name})).unwrap();
    list.as_array().unwrap().iter().find(|e| e["name"] == name).unwrap_or_else(|| panic!("{name} is not listed")).clone()
}

#[test]
fn a_control_outside_is_listed_with_its_window_and_pressed_by_its_name() {
    let (mut w, tx, _desktop) = driven();
    assert_eq!(listed(&mut w, &tx, "pane.size_position.menu")["window"], PANE);
    assert!(listed(&mut w, &tx, "canvas").get("window").is_none(), "a control of the program's window says nothing of one");
    call(&mut w, &tx, "ui.click", json!({"element": "pane.size_position.menu"})).unwrap();
    take_input(&mut w);
    assert_eq!(listed(&mut w, &tx, "pane.menu.dock")["window"], PANE);
    call(&mut w, &tx, "ui.key", json!({"key": "Escape", "window": PANE})).unwrap();
    take_input(&mut w);
    assert!(w.state().element("pane.menu.dock").is_none(), "a key goes to the window that is named");
    call(&mut w, &tx, "ui.click", json!({"element": "pane.size_position.close"})).unwrap();
    take_input(&mut w);
    assert_eq!(w.state().window_state()["paneFloating"], json!([]));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_place_is_in_the_points_of_the_window_that_is_named() {
    let (mut w, tx, _desktop) = driven();
    let close: Pos2 = w.state().element("pane.size_position.close").unwrap().rect.center();
    // The same place in the program's window is another one.
    call(&mut w, &tx, "ui.click", json!({"x": close.x, "y": close.y})).unwrap();
    take_input(&mut w);
    assert_ne!(w.state().window_state()["paneFloating"], json!([]));
    call(&mut w, &tx, "ui.click", json!({"x": close.x, "y": close.y, "window": PANE})).unwrap();
    take_input(&mut w);
    assert_eq!(w.state().window_state()["paneFloating"], json!([]));
}

#[test]
fn a_window_that_is_not_there_is_refused() {
    let (mut w, tx, _desktop) = driven();
    for (method, params) in [
        ("ui.key", json!({"key": "A", "window": "pan_zoom"})),
        ("ui.text", json!({"text": "a", "window": "shapes"})),
        ("ui.move", json!({"x": 1, "y": 1, "window": "nothing"})),
        ("ui.screenshot", json!({"path": "/nowhere.png", "window": "pan_zoom"})),
    ] {
        let said = call(&mut w, &tx, method, params).unwrap_err();
        assert!(said.contains("has no window outside the program's"), "{method}: {said}");
    }
    let said = call(&mut w, &tx, "ui.key", json!({"key": "A", "window": 1})).unwrap_err();
    assert!(said.contains("`window` must be text"), "{said}");
    assert_eq!(w.state().pending_input(), 0);
}

#[test]
fn input_for_a_second_window_waits_for_the_first_to_be_taken() {
    let (mut w, tx, _desktop) = driven();
    // Both arrive in one frame: the first queues its press and release, which take two frames.
    let first = send(&tx, "ui.click", json!({"element": "pane.size_position.menu"}));
    let second = send(&tx, "ui.key", json!({"key": "Escape"}));
    w.step();
    assert_eq!(first.try_recv().unwrap(), Ok(Value::Null));
    assert!(second.try_recv().unwrap().unwrap_err().contains("input for another window waits"));
    take_input(&mut w);
    assert!(w.state().element("pane.menu.dock").is_some(), "the click went through whole");
}

#[test]
fn a_picture_of_a_pane_outside_is_taken_of_its_window() {
    let (mut w, tx, desktop) = driven();
    let dir = TempDir::new("pane-picture");
    let path = dir.file("pane.png");
    desktop.asked(PANE);
    let answer = send(&tx, "ui.screenshot", json!({"path": path, "window": PANE}));
    w.step();
    w.step();
    let asked = desktop.asked(PANE);
    let taken = asked.into_iter().find_map(|command| if let ViewportCommand::Screenshot(taken) = command { Some(taken) } else { None });
    taken.expect("the picture is asked of the window of the pane").complete(Arc::new(ColorImage::filled([300, 400], egui::Color32::RED)));
    w.step();
    w.step();
    let answer = answer.try_recv().expect("an answer").unwrap();
    assert_eq!((answer["width"].clone(), answer["height"].clone()), (json!(300), json!(400)));
    assert!(path.exists());
}
