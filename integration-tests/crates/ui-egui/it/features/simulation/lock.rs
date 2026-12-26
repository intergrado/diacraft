//! The drawing cannot be changed while the simulation view is on.

use diacraft_engine::command_specs;
use diacraft_ui_egui::commands::ui_commands;
use egui::{Key, Modifiers};
use serde_json::json;

use super::{Process, START, TASK, element, notice, open_the_view, revision, state};
use crate::edit::text::editing::{click_at, drag_tile_to, drag_with, edit_window_on, key, shape_ids, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, move_to, run_command};

const WORDS: &str = "Close the simulation view to change the drawing.";

/// The engine's journaled commands that run in the view. `simulation.*` runs too.
const RUN_IN_THE_VIEW: &[&str] = &[
    // What a run takes its resources from.
    "bpmn.resource_add",
    "bpmn.resource_delete",
    "bpmn.resource_set",
    // Undo and Redo, saving, printing, exporting, opening and closing.
    "document.activate",
    "edit.redo",
    "edit.undo",
    "file.export",
    "file.new",
    "file.open",
    "file.print",
    "file.save",
    "file.save_as",
    "orgchart.export",
    "process.document",
    "report.export",
    // A copy, what the window shows of the page, and what is the person's: none changes the drawing.
    "dictionary.add_word",
    "dictionary.attach",
    "dictionary.clear",
    "dictionary.detach",
    "dictionary.new",
    "dictionary.remove_word",
    "dictionary.set_default",
    "dictionary.set_language",
    "edit.copy",
    "edit.copy_drawio",
    "edit.copy_excalidraw",
    "edit.copy_page_excalidraw",
    "language.add_dictionary",
    "language.remove_dictionary",
    "proofing.options",
    "spelling.ignore",
    "spelling.ignore_all",
    "window.settings.set",
];

#[test]
fn every_command_that_changes_the_drawing_is_refused_in_the_view() {
    let mut w = Process::with_arrivals(3).in_the_view();
    let before = revision(&w);
    let mut asked = 0;
    for spec in command_specs().iter().filter(|spec| spec.journal) {
        let is_let_through = spec.id.starts_with("simulation.") || RUN_IN_THE_VIEW.contains(&spec.id);
        let quiet = w.state().command_enabled(spec.id) == Err(WORDS.to_owned());
        assert_eq!(quiet, !is_let_through, "{}: whether its tiles are quiet with the words", spec.id);
        if is_let_through {
            continue;
        }
        let why = w.state_mut().execute(spec.id, &json!({})).expect_err(spec.id).to_string();
        assert!(why.contains(WORDS), "{}: {why}", spec.id);
        asked += 1;
    }
    assert!(asked >= 250, "only {asked} commands were asked");
    assert_eq!(revision(&w), before);
    for id in RUN_IN_THE_VIEW {
        assert!(command_specs().iter().any(|spec| spec.id == *id && spec.journal), "{id} is no journaled command");
    }
    run_command(&mut w, "window.simulation", json!({"on": false}));
    assert_ne!(w.state().command_enabled("page.add"), Err(WORDS.to_owned()), "the drawing can be changed again");
}

/// A command that only reads is never refused by the view.
#[test]
fn a_command_that_reads_runs_in_the_view() {
    let mut w = Process::with_arrivals(3).in_the_view();
    for spec in command_specs().iter().filter(|spec| !spec.journal) {
        assert_ne!(w.state().command_enabled(spec.id), Err(WORDS.to_owned()), "{}", spec.id);
    }
    w.state_mut().execute("document.inspect", &json!({})).unwrap();
}

#[test]
fn the_windows_commands_that_change_the_drawing_are_quiet_in_the_view() {
    let w = Process::with_arrivals(3).in_the_view();
    let is_quiet = |id: &str| w.state().command_enabled(id) == Err(WORDS.to_owned());
    for id in [
        "clipboard.cut",
        "clipboard.paste",
        "window.editText",
        "format.shape",
        "arrange.group",
        "operations.union",
        "tool.connector",
        "tool.rectangle",
    ] {
        assert!(is_quiet(id), "{id}");
    }
    for id in
        ["clipboard.copy", "tool.pointer", "tool.lasso_select", "view.zoomIn", "page.select", "edit.selectAll", "window.resources", "window.find"]
    {
        assert!(!is_quiet(id), "{id}");
    }
    assert!(ui_commands().filter(|command| is_quiet(command.id)).count() >= 120);
}

/// A dialog that was open when a program turned the view on can still be closed.
#[test]
fn a_dialog_can_be_closed_in_the_view() {
    let mut w = edit_window_on(Process::with_arrivals(3).s, super::SIZE);
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Size"}));
    open_the_view(&mut w);
    run_command(&mut w, "window.pageSetup", json!({"close": true}));
    let why = w.state_mut().execute("window.pageSetup", &json!({"tab": "Page Size"})).unwrap_err().to_string();
    assert!(why.contains(WORDS), "{why}");
}

#[test]
fn a_drag_of_a_shape_moves_nothing_and_says_why() {
    let p = Process::with_arrivals(3);
    let task = p.task;
    let mut w = p.in_the_view();
    let before = revision(&w);
    drag_with(&mut w, TASK, (TASK.0, 3.0), Modifiers::NONE);
    assert_eq!((revision(&w), notice(&w).as_str()), (before, WORDS));
    // A click still selects, and a drag over the page takes what is in its frame. The drag took the task, whose parts a click in it would take.
    w.state_mut().select(&[]);
    w.rest();
    click_at(&mut w, TASK.0, TASK.1);
    assert_eq!(w.state().window_state()["selection"], json!([task]));
    drag_with(&mut w, (START.0 - 0.8, START.1 - 1.0), (TASK.0 + 1.2, TASK.1 + 1.0), Modifiers::NONE);
    assert!(w.state().window_state()["selection"].as_array().unwrap().len() >= 2);
    assert_eq!(revision(&w), before);
}

#[test]
fn a_stretch_and_a_copy_by_a_drag_make_nothing() {
    let mut w = Process::with_arrivals(3).in_the_view();
    let (before, shapes) = (revision(&w), shape_ids(&w));
    click_at(&mut w, TASK.0, TASK.1);
    // From the middle of the right side and beyond: a sizing handle.
    drag_with(&mut w, (TASK.0 + 0.5, TASK.1), (TASK.0 + 1.5, TASK.1), Modifiers::NONE);
    drag_with(&mut w, TASK, (TASK.0, 3.0), ctrl());
    assert_eq!((revision(&w), shape_ids(&w)), (before, shapes));
}

#[test]
fn no_key_changes_the_drawing() {
    let mut w = Process::with_arrivals(3).in_the_view();
    click_at(&mut w, TASK.0, TASK.1);
    let (before, shapes) = (revision(&w), shape_ids(&w));
    for (pressed, held) in [
        (Key::Delete, Modifiers::NONE),
        (Key::Backspace, Modifiers::NONE),
        (Key::ArrowRight, Modifiers::NONE),
        (Key::D, ctrl()),
        (Key::F2, Modifiers::NONE),
        (Key::X, ctrl()),
        (Key::V, ctrl()),
        (Key::Escape, Modifiers::NONE),
    ] {
        key(&mut w, pressed, held);
        assert_eq!((revision(&w), shape_ids(&w)), (before, shapes.clone()), "{pressed:?}");
    }
    type_text(&mut w, "Zebra");
    assert_eq!((revision(&w), w.state().edited_text()), (before, None));
    let (x, y) = TASK;
    click_at(&mut w, x, y);
    click_at(&mut w, x, y);
    assert!(w.state().edited_text().is_none(), "a double click opens no editor");
    assert_eq!(state(&w)["on"], true, "no key ends the view");
}

#[test]
fn what_was_copied_is_not_pasted_in_the_view() {
    let p = Process::with_arrivals(3);
    let task = p.task;
    let mut w = edit_window_on(p.s, super::SIZE);
    run_command(&mut w, "edit.select", json!({"ids": [task]}));
    run_command(&mut w, "clipboard.copy", json!({}));
    open_the_view(&mut w);
    let (before, shapes) = (revision(&w), shape_ids(&w));
    w.input_mut().events.push(egui::Event::Paste("Zebra".to_owned()));
    w.step();
    w.rest();
    assert!(w.state_mut().execute("clipboard.paste", &json!({})).is_err());
    assert_eq!((revision(&w), shape_ids(&w)), (before, shapes));
}

#[test]
fn a_master_is_not_dropped_on_the_page() {
    let mut w = Process::with_arrivals(3).in_the_view();
    let (before, shapes) = (revision(&w), shape_ids(&w));
    drag_tile_to(&mut w, "Rectangle", 4.0, 3.0);
    assert_eq!((revision(&w), shape_ids(&w), notice(&w).as_str()), (before, shapes, WORDS));
}

/// The arrows beside a shape would add another to it.
#[test]
fn no_arrow_stands_beside_a_shape_under_the_pointer() {
    let mut w = Process::with_arrivals(3).in_the_view();
    let at = crate::edit::text::editing::at(&w, TASK.0, TASK.1);
    for _ in 0..3 {
        move_to(&mut w, at);
    }
    w.advance(std::time::Duration::from_secs(2));
    w.rest();
    assert!(crate::support::elements_named(&w, "autoconnect.").is_empty());
}

#[test]
fn undo_runs_in_the_view_and_opens_no_editor() {
    let p = Process::with_arrivals(3);
    let task = p.task;
    let mut w = edit_window_on(p.s, super::SIZE);
    run_command(&mut w, "window.editText", json!({"id": task}));
    type_text(&mut w, "Zebra");
    open_the_view(&mut w);
    let before = revision(&w);
    run_command(&mut w, "edit.undo", json!({}));
    assert_ne!(revision(&w), before);
    assert!(w.state().edited_text().is_none());
    assert!(element(&w, "simulation.status").is_some(), "the view stays");
}
