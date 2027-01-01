//! The windows of several drawings: Switch Windows and the keys go over all of them, what is typed stays with its drawing, and a drawing keeps its own name with a master in front of it.

use diacraft_engine::draw::text_view;
use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::Key;
use serde_json::{Value, json};

use crate::edit::text::editing::{key, type_text};
use crate::files::saving::{ctrl, ctrl_shift};
use crate::support::{Rest, Window, call, click, controlled_with, drawing_window, run_command};

const SIZE: [f32; 2] = [1100.0, 700.0];

fn drawings(w: &Window) -> Value {
    w.state().window_state()["drawings"].clone()
}

/// The drawing in front and the window of it in front.
fn front(w: &Window) -> (u64, u64) {
    let state = w.state().window_state();
    (state["drawings"]["active"].as_u64().unwrap(), state["views"]["active"].as_u64().unwrap())
}

fn beside(w: &mut Window) {
    w.state_mut().open_beside(landscape_session()).unwrap();
    w.rest();
}

fn show(w: &mut Window, view: u64) {
    run_command(w, "window.showView", json!({"view": view}));
}

/// Drops a rectangle on the first page and gives its `ID`.
fn drop_one(w: &mut Window) -> u32 {
    let made = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
    w.rest();
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

fn text_of(w: &Window, id: u32) -> String {
    text_view(w.state().session().document().unwrap(), 1, id).unwrap().chars
}

/// Two drawings, the first with the windows 1 and 2 and the second with the windows 3 and 4: Switch Windows shows any of them, and the keys go round them all.
#[test]
fn switch_windows_and_the_keys_go_over_the_windows_of_every_drawing() {
    let mut w = drawing_window(SIZE);
    run_command(&mut w, "window.newView", json!({}));
    beside(&mut w);
    run_command(&mut w, "window.newView", json!({}));
    assert_eq!(front(&w), (2, 4));
    show(&mut w, 1);
    assert_eq!(front(&w), (1, 1), "a window of the drawing behind comes to the front with its drawing");
    let mut seen = Vec::new();
    for _ in 0..4 {
        key(&mut w, Key::F6, ctrl());
        seen.push(front(&w));
    }
    assert_eq!(seen, [(1, 2), (2, 3), (2, 4), (1, 1)]);
    key(&mut w, Key::F6, ctrl_shift());
    assert_eq!(front(&w), (2, 4), "and back");
    let gone = w.state_mut().execute("window.showView", &json!({"view": 9})).unwrap_err().to_string();
    assert!(gone.contains("No window 9 is open"), "{gone}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// New Window and Close Window stay with the drawing in front: a window of the other is not closed, and the only window of a drawing stays though another drawing has more.
#[test]
fn new_window_and_close_window_are_the_front_drawings() {
    let mut w = drawing_window(SIZE);
    run_command(&mut w, "window.newView", json!({}));
    beside(&mut w);
    let only = w.state_mut().execute("window.closeView", &json!({})).unwrap_err().to_string();
    assert!(only.contains("This is the drawing's only window, and it stays open."), "{only}");
    run_command(&mut w, "window.newView", json!({}));
    let other = w.state_mut().execute("window.closeView", &json!({"view": 1})).unwrap_err().to_string();
    assert!(other.contains("No window 1 is open"), "{other}");
    let lists = drawings(&w)["list"].as_array().unwrap().iter().map(|d| d["views"].clone()).collect::<Vec<_>>();
    assert_eq!(lists, [json!([1, 2]), json!([3, 4])]);
}

/// Text typed in a shape and a value typed in a pane go to the drawing they were typed for. Its shape and the other drawing's have the same `ID`.
#[test]
fn what_is_typed_is_sent_to_the_drawing_it_was_typed_for() {
    let mut w = drawing_window(SIZE);
    beside(&mut w);
    let other = drop_one(&mut w);
    show(&mut w, 1);
    let shape = drop_one(&mut w);
    assert_eq!(shape, other);
    run_command(&mut w, "window.editText", json!({"id": shape}));
    type_text(&mut w, "abc");
    key(&mut w, Key::F6, ctrl());
    assert_eq!((front(&w).0, w.state().window_state()["editingText"].clone()), (2, json!(false)));
    assert_eq!(text_of(&w, other), "", "the other drawing's shape has none of it");
    show(&mut w, 1);
    assert_eq!(text_of(&w, shape), "abc");

    run_command(&mut w, "edit.select", json!({"ids": [shape]}));
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
    let steps = |w: &Window| w.state().session().history().unwrap().undo_len();
    let before = steps(&w);
    let width = w.state().element("pane.size.width").unwrap().rect.center();
    click(&mut w, width);
    key(&mut w, Key::A, ctrl());
    type_text(&mut w, "4.5");
    w.state_mut().execute("window.showView", &json!({"view": 2})).unwrap();
    w.rest();
    let width_of = |w: &Window, id: u32| diacraft_engine::draw::shape_frame(w.state().session().document().unwrap(), 1, id).unwrap().width;
    assert!((width_of(&w, other) - 4.5).abs() > 0.5, "the other drawing's shape kept its width");
    show(&mut w, 1);
    assert!((width_of(&w, shape) - 4.5).abs() < 1e-6, "the value went to the shape it was typed for: {}", width_of(&w, shape));
    assert_eq!(steps(&w), before + 1);
}

/// A program edits a master of the first drawing and changes it. The drawing is named and said to be unchanged as before, whichever of its documents is on view, and the master's window has a name
/// and a change of its own.
#[test]
fn a_drawing_keeps_its_name_while_a_program_edits_a_master_of_it() {
    let (mut w, tx) = controlled_with(|app| app.with_inline_pictures(bundled_drawer()));
    let run = |w: &mut Window, command: &str, params: Value| {
        call(w, &tx, "engine.execute", json!({"command": command, "params": params})).unwrap_or_else(|e| panic!("`{command}` failed: {e}"))
    };
    let dir = crate::support::TempDir::new("drawings-master");
    run(&mut w, "file.new", json!({}));
    run(&mut w, "shape.drop", json!({"page": 1, "master": "rectangle", "x": 2.0, "y": 2.0}));
    run(&mut w, "file.save_as", json!({"path": dir.file("plan.vsdx")}));
    let named_as = |w: &Window| (drawings(w)["list"][0]["title"].clone(), drawings(w)["list"][0]["unsaved"].clone());
    let first = named_as(&w);
    assert_eq!(first, (json!("plan.vsdx"), json!(false)));
    let master = w.state().session().document().and_then(|doc| doc.masters.iter().next().map(|master| master.id)).expect("a master");
    run(&mut w, "master.edit", json!({"master": master}));
    let shape = w.state().session().document().unwrap().pages.iter().next().unwrap().shapes.iter().next().unwrap().id;
    run(&mut w, "sheet.set_cell", json!({"id": shape, "page": 1, "cell": "FillForegnd", "formula": "4"}));
    assert!(w.state().session().is_dirty(), "the master's window has changes");
    let named = w.state().display_name();
    assert_ne!(named, "plan.vsdx", "the master is on view");
    assert_eq!(named_as(&w), first, "and the drawing is named as before, with no changes of its own");

    beside(&mut w);
    assert_eq!(named_as(&w), first, "behind another drawing too");
    show(&mut w, 2);
    assert_eq!((w.state().display_name(), w.state().session().is_dirty()), (named, true), "the master is on view again, with its change");
    assert_eq!(named_as(&w), first);
}
