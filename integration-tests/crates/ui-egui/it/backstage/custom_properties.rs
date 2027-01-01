//! The Custom Properties dialog of the File view's Info page: while another drawing takes the place of the one it was opened on, and at its limit of rows.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use diacraft_doc::is_program_property;
use diacraft_engine::Session;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{ControlRequest, DiacraftApp};
use egui::accesskit::Role;
use egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, Pos2, TouchPhase, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window, type_text};
use crate::support::{Rest, TempDir, Window, click, fast_window, move_to, press, run_command, send};

/// A drawing in a file, with the one custom property `Client`.
fn drawing_of(dir: &TempDir, name: &str, client: &str) -> PathBuf {
    let path = dir.file(name);
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("document.set_properties", &json!({"custom": [{"name": "Client", "type": "text", "value": client}]})).unwrap();
    session.execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();
    path
}

/// A program opens the file at `path`: it is read on a thread, in a session of its own that takes the place of the window's, whatever dialog is up. (A person's open is a tab of its own, and
/// none is made under a dialog.)
fn open(w: &mut Window, tx: &Sender<ControlRequest>, path: &Path) {
    let answer = send(tx, "engine.execute", json!({"command": "file.open", "params": {"path": path}}));
    let started = Instant::now();
    loop {
        w.step();
        if let Ok(reply) = answer.try_recv() {
            reply.expect("the file opens");
            break;
        }
        assert!(started.elapsed() < Duration::from_secs(30), "file.open was not answered in 30 s");
        std::thread::sleep(Duration::from_millis(5));
    }
    w.rest();
    assert_eq!(w.state().session().path(), Some(path));
}

/// The dialog knows by the drawing's revision that the drawing changed under it. The revisions of an opened drawing start again, so another drawing just opened has the same one: what was
/// changed in the dialog is not written to it, by the place the property had in the drawing that is gone.
#[test]
fn a_change_of_a_custom_property_is_not_written_to_a_drawing_opened_under_the_dialog() {
    let dir = TempDir::new("custom-properties-swap");
    let (first, second) = (drawing_of(&dir, "first.vsdx", "Northwind"), drawing_of(&dir, "second.vsdx", "Contoso"));
    let (tx, requests) = channel();
    let app = DiacraftApp::new(Session::new(), Some(requests)).with_inline_pictures(bundled_drawer());
    let mut w = fast_window(app, [1280.0, 900.0]);
    open(&mut w, &tx, &first);
    let revision = w.state().session().revision();
    run_command(&mut w, "window.customProperties", json!({}));
    let remove = w.get_by_label("Remove").rect().center();
    click(&mut w, remove);
    w.rest();
    open(&mut w, &tx, &second);
    assert_eq!(w.state().session().revision(), revision, "two drawings just opened have one revision");
    if w.state().element("doc-properties.ok").is_some() {
        press(&mut w, "doc-properties.ok");
        w.rest();
    }
    // A save writes properties of its own beside a person's (the build of the program, its units), which the dialog does not list.
    let custom = &w.state().session().document().unwrap().props.custom;
    let clients: Vec<String> = custom.iter().map(|p| p.name.to_string()).filter(|name| !is_program_property(name)).collect();
    assert_eq!(clients, ["Client"], "the second drawing lost the property that was removed from the first");
}

/// A new drawing with `count` custom properties, `P0` on, and the dialog open over them.
fn dialog_of(count: usize) -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    let custom: Vec<Value> = (0..count).map(|n| json!({"name": format!("P{n}"), "type": "text", "value": "v"})).collect();
    run_command(&mut w, "document.set_properties", json!({ "custom": custom }));
    run_command(&mut w, "window.customProperties", json!({}));
    w
}

/// Turns the wheel over the middle of the dialog until the list is at its end, where "Add property" is.
fn to_the_end_of_the_list(w: &mut Window) {
    let middle = w.ctx.content_rect().center();
    for _ in 0..3 {
        move_to(w, middle);
    }
    w.input_mut().events.push(Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0.0, -100_000.0),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: MouseWheelSource::Unknown,
    });
    for _ in 0..30 {
        w.step();
    }
}

/// The names of the custom properties of the window's drawing.
fn names(w: &Window) -> Vec<String> {
    w.state().session().document().map_or_else(Vec::new, |doc| doc.props.custom.iter().map(|p| p.name.to_string()).collect())
}

/// Where the topmost "Remove" is, which is the first property's.
fn first_remove(w: &Window) -> Pos2 {
    w.query_all_by_label("Remove").map(|node| node.rect()).min_by(|a, b| a.top().total_cmp(&b.top())).unwrap().center()
}

/// The name boxes of the rows as they are drawn, from the first: what each holds and whether it has the keyboard.
fn name_boxes(w: &Window) -> Vec<(String, bool)> {
    w.query_all_by_label("Name").map(|node| (node.accesskit_node().value().unwrap_or_default(), node.accesskit_node().is_focused())).collect()
}

/// What the window says of a property or of the drawing: an error of the dialog is among it.
fn said(w: &Window) -> Vec<String> {
    let labels = w.query_all(By::new().role(Role::Label)).filter_map(|node| node.accesskit_node().value());
    labels.filter(|words| words.contains("propert") || words.contains("drawing")).collect()
}

/// The dialog counts the rows that stand: at 256 taking one away lets a new one in before OK, which writes 256 in one step.
#[test]
fn taking_one_of_256_custom_properties_away_lets_a_new_one_in_before_ok() {
    let mut w = dialog_of(256);
    assert!(w.state().element("doc-properties.add").is_none(), "256 stand and none is taken away: no more");
    let steps = w.state().session().history().unwrap().undo_len();
    let remove = first_remove(&w);
    for _ in 0..3 {
        move_to(&mut w, remove);
    }
    assert_eq!(first_remove(&w), remove, "the card is where it opened while the pointer comes to a button");
    click(&mut w, remove);
    w.rest();
    assert_eq!(name_boxes(&w).first(), Some(&("P1".to_owned(), false)), "the first property is taken away");
    assert!(w.state().element("doc-properties.add").is_some(), "one is taken away: one more");
    to_the_end_of_the_list(&mut w);
    press(&mut w, "doc-properties.add");
    assert_eq!(name_boxes(&w).last(), Some(&(String::new(), true)), "the new row's name box is empty and has the keyboard");
    type_text(&mut w, "Late");
    assert_eq!(name_boxes(&w).last().map(|name| name.0.as_str()), Some("Late"), "what was typed is in the new row");
    assert!(w.state().element("doc-properties.add").is_none(), "256 stand again");
    press(&mut w, "doc-properties.ok");
    w.rest();
    assert!(w.state().element("doc-properties.ok").is_none(), "OK closed the dialog; it says {:?}", said(&w));
    let names = names(&w);
    let missing: Vec<String> = (0..256).map(|n| format!("P{n}")).filter(|name| !names.contains(name)).collect();
    let new: Vec<String> = names.iter().filter(|name| !name.starts_with('P')).cloned().collect();
    assert_eq!((names.len(), missing, new), (256, vec!["P0".to_owned()], vec!["Late".to_owned()]), "OK wrote 256: the new one for the first");
    assert_eq!(w.state().session().history().unwrap().undo_len(), steps + 1, "one undo step");
}
