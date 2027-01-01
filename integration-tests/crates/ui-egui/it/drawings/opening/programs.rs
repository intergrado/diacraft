//! What a program opens: `file.new` and `file.open` replace the drawing in front as before, and `window.openDrawing` adds a tab and answers with the number of the drawing.

use std::sync::mpsc::Sender;

use diacraft_engine::file_access::AutomationRoots;
use diacraft_ui_egui::ControlRequest;

use super::*;
use crate::support::{call, controlled_with, send};

type Channel = Sender<ControlRequest>;

/// A window with a control channel, on a changed drawing.
fn controlled_and_changed(build: impl FnOnce(DiacraftApp) -> DiacraftApp) -> (Window, Channel) {
    let (mut w, tx) = controlled_with(build);
    run_command(&mut w, "file.new", json!({}));
    change(&mut w);
    assert_eq!(drawings(&w), [("Drawing1".to_owned(), true)]);
    (w, tx)
}

/// Runs `command` over the channel, and draws until its answer has come: a file is read on a thread.
fn execute(w: &mut Window, tx: &Channel, command: &str, params: Value) -> Result<Value, String> {
    let answer = send(tx, "engine.execute", json!({"command": command, "params": params}));
    for _ in 0..6000 {
        w.step();
        if let Ok(reply) = answer.try_recv() {
            w.rest();
            return reply;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("`{command}` was not answered in 30 s");
}

#[test]
fn a_program_s_file_open_and_file_new_replace_as_before() {
    let dir = TempDir::new("program-replaces");
    let (plan, house) = (saved(&dir, "plan.diacraft", 2), saved(&dir, "house.diacraft-template", 1));
    let (mut w, tx) = controlled_and_changed(|app| app);
    for (command, params, title, count) in [
        ("file.open", json!({"path": plan}), "plan.diacraft", 2),
        // The file that is on view is read again: this is how a program goes back to it.
        ("file.open", json!({"path": plan}), "plan.diacraft", 2),
        ("file.new", json!({}), "Drawing2", 0),
        ("file.new", json!({"template": house}), "Drawing3", 1),
        ("file.open", json!({"path": plan, "as_copy": true}), "Copy of plan.diacraft", 2),
    ] {
        let answer = execute(&mut w, &tx, command, params).unwrap();
        assert!(answer["pages"].is_array() && answer.get("drawing").is_none(), "{command}: the answer is the engine's: {answer}");
        assert_eq!(drawings(&w), [(title.to_owned(), false)], "{command}");
        assert_eq!((front(&w), shapes(&w, 1)), (1, count), "{command}: in the same tab");
        change(&mut w);
    }
    assert!(!w.state().prompt_open());
}

#[test]
fn window_open_drawing_answers_with_its_number() {
    let dir = TempDir::new("program-tab");
    let (plan, house) = (saved(&dir, "plan.diacraft", 2), saved(&dir, "house.diacraft-template", 1));
    let (mut w, tx) = controlled_and_changed(|app| app);
    let rows = [
        (json!({"path": plan}), "plan.diacraft", 2),
        (json!({"template": "basic_flowchart"}), "Drawing2", 3),
        (json!({"template": house}), "Drawing3", 4),
        (json!({"sample": "order_process"}), "Drawing4", 5),
    ];
    for (params, title, number) in rows {
        let answer = execute(&mut w, &tx, "window.openDrawing", params.clone()).unwrap();
        assert_eq!(answer["drawing"], number, "{params}: {answer}");
        assert!(answer["pages"].is_array(), "{params}: the drawing is told as `file.open` and `file.new` tell it: {answer}");
        assert_eq!((front(&w), titles(&w).last().map(String::as_str)), (number, Some(title)), "{params}: in front, at the end of the row");
    }
    assert_eq!(drawings(&w)[0], ("Drawing1".to_owned(), true), "the first is as it was");
    // The number names the drawing in the next request, wherever it stands.
    let request = json!({"command": "shape.drop", "drawing": 2, "params": {"master": "rectangle", "page": 1, "x": 5.0, "y": 5.0}});
    call(&mut w, &tx, "engine.execute", request).unwrap();
    assert_eq!((shapes(&w, 2), front(&w)), (3, 5));
    // A file that is open already goes to its tab, with the change made there.
    let again = execute(&mut w, &tx, "window.openDrawing", json!({"path": plan})).unwrap();
    assert_eq!(again, json!({"drawing": 2, "already_open": true}));
    assert_eq!((front(&w), titles(&w).len(), shapes(&w, 2)), (2, 5, 3));
}

/// The start's drawing gives way to a program's as it does to a person's: the number is that of its tab.
#[test]
fn window_open_drawing_takes_the_tab_of_the_untouched_start() {
    let mut w = window(DiacraftApp::new(start_session(), None));
    let answer = w.state_mut().execute("window.openDrawing", &json!({"template": "basic_flowchart"})).unwrap();
    w.rest();
    assert_eq!((&answer["drawing"], titles(&w)), (&json!(1), vec!["Drawing2".to_owned()]));
}

#[test]
fn window_open_drawing_is_refused_in_words() {
    let dir = TempDir::new("program-tab-refused");
    let (granted, plan) = (dir.file("granted"), saved(&dir, "plan.diacraft", 2));
    std::fs::create_dir(&granted).unwrap();
    let roots = AutomationRoots::new(&[granted.as_path()], &[]).unwrap();
    let (mut w, tx) = controlled_and_changed(move |app| app.with_automation_roots(roots));
    for (params, words) in [
        (json!({"path": plan}), "outside the folders granted for reading"),
        (json!({"path": granted.join("no.diacraft")}), "`file.open` failed"),
        (json!({"template": "no_such_template"}), "no_such_template"),
        (json!({"sample": "no_such_sample"}), "no_such_sample"),
        (json!({}), "give one of `path`, `template` and `sample`"),
        (json!({"file": plan}), "unknown parameter `file`; the command takes: path, template, sample"),
    ] {
        let refused = execute(&mut w, &tx, "window.openDrawing", params.clone()).unwrap_err();
        assert!(refused.contains(words), "{params}: {refused}");
        assert_eq!(drawings(&w), [("Drawing1".to_owned(), true)], "{params}: no tab is left");
    }
    // Under a dialog no drawing comes to the front, so nothing is read for one.
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Size"}));
    assert!(w.state().is_modal_open());
    let held = execute(&mut w, &tx, "window.openDrawing", json!({"sample": "order_process"})).unwrap_err();
    assert!(held.starts_with("command `window.openDrawing` is not available right now: Finish or close what is open first."), "{held}");
}
