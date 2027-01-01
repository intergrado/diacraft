//! The ticks of a role row in the Shape Data window: written before a click on Save, Undo, File, the pane's close button or the page acts, before
//! a drawing comes to the front and when the window closes.

use std::path::Path;

use diacraft_engine::Session;
use diacraft_testkit::fixtures::landscape_session;
use egui::{Key, Modifiers, ViewportEvent, ViewportId};
use serde_json::{Value, json};

use super::resources::{add, bpmn_window, number, role, set_role};
use crate::edit::text::editing::{click_at, key, shape_ids};
use crate::panes::panes::click_on;
use crate::support::{Rest, TempDir, Window, press, run_command};

const SAVED: &str = "saved.diacraft";

/// A BPMN window with a task whose Informed holds `informed`, the resources `resources` in the list, saved clean to a scratch file.
fn saved_task_window(what: &str, resources: &[&str], informed: &[&str]) -> (Window, u32, TempDir) {
    let dir = TempDir::new(what);
    let path = dir.file(SAVED);
    let (mut w, task) = bpmn_window([1280.0, 900.0]);
    for name in resources {
        add(&mut w, name);
    }
    set_role(&mut w, task, "informed", informed);
    run_command(&mut w, "file.save_as", json!({"path": path.to_str().unwrap()}));
    assert!(!w.state().is_dirty(), "the setup is saved and clean");
    (w, task, dir)
}

/// The Informed role of the tasks `ids` in the drawing saved at `path`.
fn saved_informed(path: &Path, ids: &[u32]) -> Vec<Value> {
    let mut saved = Session::new();
    saved.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let told = saved.execute("bpmn.raci", &json!({"ids": ids})).unwrap();
    told["activities"].as_array().unwrap().iter().map(|activity| activity["informed"].clone()).collect()
}

fn steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

fn open_pane(w: &mut Window, ids: &[u32]) {
    run_command(w, "edit.select", json!({"ids": ids}));
    run_command(w, "window.pane", json!({"pane": "shape_data", "shown": true}));
}

fn open_informed(w: &mut Window) {
    click_on(w, "pane.data.BpmnInformed");
    assert!(w.state().element("pane.data.BpmnInformed.editList").is_some(), "the tick list is open");
}

fn tick(w: &mut Window, name: &str) {
    let id = number(w, name);
    click_on(w, &format!("pane.data.BpmnInformed.item.{id}"));
}

/// The first drawing's `unsaved` mark, found by one of its views.
fn drawing_is_unsaved(w: &Window, view: u64) -> bool {
    w.state().window_state()["drawings"]["list"]
        .as_array()
        .unwrap()
        .iter()
        .find(|drawing| drawing["views"].as_array().unwrap().iter().any(|one| one.as_u64() == Some(view)))
        .and_then(|drawing| drawing["unsaved"].as_bool())
        .unwrap_or(false)
}

/// A click on the empty page writes Finance and Clerk as one undo step.
#[test]
fn a_click_on_the_empty_page_writes_the_role_ticks_as_one_step() {
    let (mut w, task, dir) = saved_task_window("role-page", &["Clerk", "Finance"], &["Finance"]);
    let path = dir.file(SAVED);
    open_pane(&mut w, &[task]);
    let before = steps(&w);
    open_informed(&mut w);
    tick(&mut w, "Clerk");
    assert_eq!(steps(&w), before, "ticking alone writes nothing yet");
    assert!(!w.state().is_dirty(), "the drawing is clean while the tick waits");
    click_at(&mut w, 5.0, 2.5);
    assert_eq!(role(&mut w, task, "informed"), json!(["Finance", "Clerk"]), "Finance and Clerk are in the drawing");
    assert_eq!(steps(&w), before + 1, "one undo step");
    assert!(w.state().is_dirty(), "the drawing counts as changed");
    assert_eq!(saved_informed(&path, &[task]), [json!(["Finance"])], "the saved file is unchanged until Save");
}

/// A click on Save writes both names into the saved file, and the drawing is not changed after the save.
#[test]
fn a_click_on_save_writes_the_role_ticks_into_the_saved_file() {
    let (mut w, task, dir) = saved_task_window("role-save", &["Clerk", "Finance"], &["Finance"]);
    let path = dir.file(SAVED);
    open_pane(&mut w, &[task]);
    open_informed(&mut w);
    tick(&mut w, "Clerk");
    click_on(&mut w, "qat.Save");
    assert_eq!(role(&mut w, task, "informed"), json!(["Finance", "Clerk"]), "the drawing holds both names");
    assert_eq!(saved_informed(&path, &[task]), [json!(["Finance", "Clerk"])], "the saved file holds both names");
    assert!(!w.state().is_dirty(), "the drawing is saved, not saved and then changed");
}

/// File, then Save: the ticks are written before the File view acts, and the file holds both names.
#[test]
fn a_click_on_file_and_save_writes_the_role_ticks_into_the_saved_file() {
    let (mut w, task, dir) = saved_task_window("role-file-save", &["Clerk", "Finance"], &["Finance"]);
    let path = dir.file(SAVED);
    open_pane(&mut w, &[task]);
    open_informed(&mut w);
    tick(&mut w, "Clerk");
    click_on(&mut w, "tab.File");
    click_on(&mut w, "backstage.Save");
    assert_eq!(role(&mut w, task, "informed"), json!(["Finance", "Clerk"]), "the drawing holds both names");
    assert_eq!(saved_informed(&path, &[task]), [json!(["Finance", "Clerk"])], "the saved file holds both names");
    assert!(!w.state().is_dirty(), "the drawing is saved, not saved and then changed");
}

/// A click on Undo takes back the tick alone, Finance stays, and one Redo brings Clerk back.
#[test]
fn a_click_on_undo_takes_back_the_role_tick_alone_and_redo_brings_it_back() {
    let (mut w, task, dir) = saved_task_window("role-undo", &["Clerk", "Finance"], &["Finance"]);
    let path = dir.file(SAVED);
    open_pane(&mut w, &[task]);
    let before = steps(&w);
    open_informed(&mut w);
    tick(&mut w, "Clerk");
    click_on(&mut w, "qat.Undo");
    assert_eq!(role(&mut w, task, "informed"), json!(["Finance"]), "Clerk alone is taken back and Finance stays");
    assert_eq!(steps(&w), before, "one step was taken back");
    assert!(!w.state().is_dirty(), "the drawing is back at what was saved");
    assert_eq!(saved_informed(&path, &[task]), [json!(["Finance"])], "the file is still as saved");
    click_on(&mut w, "qat.Redo");
    assert_eq!(role(&mut w, task, "informed"), json!(["Finance", "Clerk"]), "one Redo brings Clerk back");
    assert_eq!(steps(&w), before + 1);
    assert!(w.state().is_dirty(), "the drawing counts as changed again");
    assert_eq!(saved_informed(&path, &[task]), [json!(["Finance"])], "the file is unchanged by Redo");
}

/// The pane's close button writes both names; opening the pane again writes nothing more.
#[test]
fn a_click_on_the_panes_close_button_writes_the_role_ticks() {
    let (mut w, task, dir) = saved_task_window("role-close-pane", &["Clerk", "Finance"], &["Finance"]);
    let path = dir.file(SAVED);
    open_pane(&mut w, &[task]);
    let before = steps(&w);
    open_informed(&mut w);
    tick(&mut w, "Clerk");
    click_on(&mut w, "pane.shape_data.close");
    assert!(w.state().element("pane.shape_data").is_none(), "the pane is closed");
    assert_eq!(role(&mut w, task, "informed"), json!(["Finance", "Clerk"]), "both names are written");
    assert_eq!(steps(&w), before + 1, "one undo step");
    assert!(w.state().is_dirty(), "the drawing counts as changed");
    assert_eq!(saved_informed(&path, &[task]), [json!(["Finance"])], "the saved file is unchanged until Save");
    let (written_steps, revision) = (steps(&w), w.state().session().revision());
    run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": true}));
    assert!(w.state().element("pane.data.BpmnInformed").is_some(), "the pane is open again");
    assert_eq!(role(&mut w, task, "informed"), json!(["Finance", "Clerk"]), "the row still holds both names");
    assert_eq!((steps(&w), w.state().session().revision()), (written_steps, revision), "the pane opened again writes nothing more");
}

/// Closing the window writes the ticks first, so the question about unsaved changes comes.
#[test]
fn closing_the_window_writes_the_role_ticks_before_asking_about_unsaved_changes() {
    let (mut w, task, dir) = saved_task_window("role-window-close", &["Clerk", "Finance"], &["Finance"]);
    let path = dir.file(SAVED);
    open_pane(&mut w, &[task]);
    open_informed(&mut w);
    tick(&mut w, "Clerk");
    assert!(!w.state().is_dirty(), "the drawing is clean while the tick waits");
    w.input_mut().viewports.entry(ViewportId::ROOT).or_default().events.push(ViewportEvent::Close);
    w.step();
    assert!(w.state().prompt_open(), "the close asks about the unsaved changes");
    assert_eq!(role(&mut w, task, "informed"), json!(["Finance", "Clerk"]), "the ticks are in the drawing");
    assert!(w.state().is_dirty(), "the drawing counts as changed");
    assert_eq!(saved_informed(&path, &[task]), [json!(["Finance"])], "nothing is written to the file before the answer");
}

/// Another drawing coming to the front leaves the ticks in the drawing they were made in, which counts as changed.
#[test]
fn switching_drawings_writes_the_role_ticks_to_the_drawing_they_were_made_in() {
    let (mut w, task, dir) = saved_task_window("role-switch", &["Clerk", "Finance"], &["Finance"]);
    let path = dir.file(SAVED);
    open_pane(&mut w, &[task]);
    let first_view = w.state().window_state()["views"]["active"].as_u64().unwrap();
    open_informed(&mut w);
    tick(&mut w, "Clerk");
    let other_view = w.state_mut().open_behind(landscape_session()).expect("a second drawing fits");
    w.rest();
    press(&mut w, &format!("view-tab.{other_view}"));
    w.rest();
    assert!(drawing_is_unsaved(&w, first_view), "the drawing the ticks were made in counts as changed");
    assert!(!drawing_is_unsaved(&w, u64::from(other_view)), "the other drawing is not changed");
    press(&mut w, &format!("view-tab.{first_view}"));
    w.rest();
    assert_eq!(role(&mut w, task, "informed"), json!(["Finance", "Clerk"]), "the ticks are in the drawing they were made in");
    assert!(w.state().is_dirty(), "and that drawing counts as changed");
    assert_eq!(saved_informed(&path, &[task]), [json!(["Finance"])], "the saved file is unchanged until Save");
}

/// A second tick keeps the list open and writes nothing yet; two ticks and a click on the page are one undo step.
#[test]
fn a_second_role_tick_keeps_the_list_open_and_two_ticks_then_the_page_are_one_step() {
    let (mut w, task, dir) = saved_task_window("role-two-ticks", &["Clerk", "Finance", "Auditor"], &["Finance"]);
    let path = dir.file(SAVED);
    open_pane(&mut w, &[task]);
    let before = steps(&w);
    open_informed(&mut w);
    tick(&mut w, "Clerk");
    assert!(w.state().element("pane.data.BpmnInformed.editList").is_some(), "the list stays open after the first tick");
    assert_eq!(steps(&w), before, "the first tick writes nothing yet");
    tick(&mut w, "Auditor");
    assert!(w.state().element("pane.data.BpmnInformed.editList").is_some(), "the list stays open after the second tick");
    assert_eq!(steps(&w), before, "the second tick writes nothing yet");
    assert_eq!(role(&mut w, task, "informed"), json!(["Finance"]), "the drawing still holds Finance only");
    assert!(!w.state().is_dirty(), "the drawing is still clean");
    click_at(&mut w, 5.0, 2.5);
    assert_eq!(role(&mut w, task, "informed"), json!(["Finance", "Clerk", "Auditor"]), "both ticks are in the drawing");
    assert_eq!(steps(&w), before + 1, "two ticks and a click on the page are one undo step");
    assert!(w.state().is_dirty(), "the drawing counts as changed");
    assert_eq!(saved_informed(&path, &[task]), [json!(["Finance"])], "the saved file is unchanged until Save");
}

/// Several tasks selected, ticked, then Save: each task has the row as the ticks leave it.
#[test]
fn several_tasks_selected_and_ticked_get_the_role_row_before_save() {
    let dir = TempDir::new("role-several-save");
    let path = dir.file(SAVED);
    let (mut w, first) = bpmn_window([1280.0, 900.0]);
    run_command(&mut w, "shape.drop", json!({"master": "bpmn.task", "page": 1, "x": 6.0, "y": 6.0}));
    let second = *shape_ids(&w).last().unwrap();
    add(&mut w, "Clerk");
    add(&mut w, "Finance");
    set_role(&mut w, first, "informed", &["Finance"]);
    set_role(&mut w, second, "informed", &["Finance"]);
    run_command(&mut w, "file.save_as", json!({"path": path.to_str().unwrap()}));
    assert!(!w.state().is_dirty(), "the setup is saved and clean");
    open_pane(&mut w, &[first, second]);
    let before = steps(&w);
    open_informed(&mut w);
    tick(&mut w, "Clerk");
    assert_eq!(steps(&w), before, "ticking alone writes nothing yet");
    click_on(&mut w, "qat.Save");
    assert_eq!(role(&mut w, first, "informed"), json!(["Finance", "Clerk"]), "the first task has the row as the ticks leave it");
    assert_eq!(role(&mut w, second, "informed"), json!(["Finance", "Clerk"]), "the second task has the row as the ticks leave it");
    assert_eq!(
        saved_informed(&path, &[first, second]),
        [json!(["Finance", "Clerk"]), json!(["Finance", "Clerk"])],
        "the saved file holds the row for each task"
    );
    assert!(!w.state().is_dirty(), "the drawing is saved, not saved and then changed");
}

/// Escape and the arrow keys in the list do what they did: Escape drops the ticks, the arrows move and Space ticks.
#[test]
fn escape_and_the_arrow_keys_in_the_role_list_do_as_before() {
    {
        let (mut w, task, dir) = saved_task_window("role-escape", &["Clerk", "Finance", "Auditor"], &["Finance"]);
        let path = dir.file(SAVED);
        open_pane(&mut w, &[task]);
        let before = steps(&w);
        open_informed(&mut w);
        key(&mut w, Key::ArrowDown, Modifiers::NONE);
        key(&mut w, Key::Space, Modifiers::NONE);
        key(&mut w, Key::Escape, Modifiers::NONE);
        assert!(w.state().element("pane.data.BpmnInformed.editList").is_none(), "Escape closes the list");
        assert_eq!(steps(&w), before, "Escape writes nothing");
        assert_eq!(role(&mut w, task, "informed"), json!(["Finance"]), "the drawing is unchanged");
        assert!(!w.state().is_dirty(), "the drawing is still clean");
        assert_eq!(saved_informed(&path, &[task]), [json!(["Finance"])], "the file is unchanged");
    }
    {
        let (mut w, task, dir) = saved_task_window("role-arrows", &["Clerk", "Finance", "Auditor"], &["Finance"]);
        let path = dir.file(SAVED);
        open_pane(&mut w, &[task]);
        let before = steps(&w);
        open_informed(&mut w);
        key(&mut w, Key::ArrowDown, Modifiers::NONE);
        key(&mut w, Key::Space, Modifiers::NONE);
        key(&mut w, Key::ArrowUp, Modifiers::NONE);
        key(&mut w, Key::Space, Modifiers::NONE);
        key(&mut w, Key::ArrowDown, Modifiers::NONE);
        key(&mut w, Key::ArrowDown, Modifiers::NONE);
        key(&mut w, Key::Space, Modifiers::NONE);
        assert!(w.state().element("pane.data.BpmnInformed.editList").is_some(), "the list stays open while ticking by keyboard");
        assert_eq!(steps(&w), before, "nothing is written before Enter");
        key(&mut w, Key::Enter, Modifiers::NONE);
        assert!(w.state().element("pane.data.BpmnInformed.editList").is_none(), "Enter closes the list");
        assert_eq!(role(&mut w, task, "informed"), json!(["Clerk", "Auditor"]), "the arrows moved and Space ticked the rows under them");
        assert_eq!(steps(&w), before + 1, "Enter writes one step");
        assert!(w.state().is_dirty(), "the drawing counts as changed");
        assert_eq!(saved_informed(&path, &[task]), [json!(["Finance"])], "the saved file is unchanged until Save");
    }
}
