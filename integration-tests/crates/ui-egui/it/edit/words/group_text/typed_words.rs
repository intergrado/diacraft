//! **What a command wrote on a group is what typing opens**: F2 and a double click on a BPMN Task open the words that are seen, those a command gave it and those an earlier
//! version left on the group itself, and Find selects the Task whose words it found.

use egui::{Key, Modifiers};
use serde_json::{Value, json};

use diacraft_engine::doc::Owner;
use diacraft_engine::draw::text_view;

use crate::edit::text::editing::{click_at, edit_window, key, type_text};
use crate::support::{Rest, Window, run_command};

fn page_of(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn command(w: &mut Window, id: &str, params: Value) -> Value {
    let answer = w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"));
    w.rest();
    answer
}

/// A Task in the middle of the page, at (4, 5) inches.
fn task(w: &mut Window) -> u32 {
    let page = page_of(w);
    u32::try_from(command(w, "shape.drop", json!({"master": "bpmn.task", "page": page, "x": 4.0, "y": 5.0}))["id"].as_u64().unwrap()).unwrap()
}

/// The words the shape `id` holds itself.
fn chars(w: &Window, id: u32) -> String {
    text_view(w.state().session().document().unwrap(), page_of(w), id).unwrap().chars
}

/// The last member of the group `id`.
fn member(w: &Window, id: u32) -> u32 {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(page_of(w)), id).unwrap();
    doc.shape(&at).unwrap().children.iter().next_back().unwrap().id
}

/// The words stand on the group, as a command of an earlier version left them.
fn earlier(w: &mut Window, id: u32) {
    let page = page_of(w);
    command(w, "sheet.set_cell", json!({"id": id, "page": page, "cell": "IsTextEditTarget", "formula": "1"}));
    command(w, "shape.set_text", json!({"id": id, "page": page, "text": "Old words"}));
    command(w, "sheet.set_cell", json!({"id": id, "page": page, "cell": "IsTextEditTarget", "formula": ""}));
    assert_eq!(chars(w, id), "Old words");
}

#[test]
fn f2_on_a_task_opens_the_words_a_command_gave_it() {
    let mut w = edit_window([1280.0, 900.0]);
    let id = task(&mut w);
    let page = page_of(&w);
    command(&mut w, "shape.set_text", json!({"id": id, "page": page, "text": "Draft"}));
    w.state_mut().select(&[id]);
    w.rest();
    key(&mut w, Key::F2, Modifiers::NONE);
    assert_eq!(w.state().edited_text_shape(), Some(member(&w, id)), "over the member that typing goes to");
    assert_eq!(w.state().edited_text(), Some("Draft"), "with the words in it, not an empty box over them");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn f2_and_a_double_click_on_a_task_that_holds_words_of_its_own_open_those_words() {
    let mut w = edit_window([1280.0, 900.0]);
    let id = task(&mut w);
    earlier(&mut w, id);
    w.state_mut().select(&[id]);
    w.rest();
    key(&mut w, Key::F2, Modifiers::NONE);
    assert_eq!(w.state().edited_text_shape(), Some(id), "the words that are seen are the group's");
    assert_eq!(w.state().edited_text(), Some("Old words"));
    type_text(&mut w, "New words");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(chars(&w, id), "New words");
    assert_eq!(chars(&w, member(&w, id)), "", "nothing is typed over them on the member");
    w.state_mut().select(&[]);
    for _ in 0..40 {
        w.step();
    }
    click_at(&mut w, 4.0, 5.0);
    click_at(&mut w, 4.0, 5.0);
    assert_eq!(w.state().edited_text_shape(), Some(id), "a double click");
    assert_eq!(w.state().edited_text(), Some("New words"));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn find_selects_the_task_whose_words_it_found() {
    let mut w = edit_window([1280.0, 900.0]);
    let id = task(&mut w);
    let page = page_of(&w);
    // As typing on the task leaves them.
    let holder = member(&w, id);
    command(&mut w, "shape.set_text", json!({"id": holder, "page": page, "text": "Approve invoice"}));
    w.state_mut().select(&[]);
    run_command(&mut w, "window.find", json!({ "what": "Approve", "action": "next" }));
    assert_eq!(w.state().selection(), [id], "the Task, not the member that holds its words");
    let line = w.state().window_state()["find"]["line"].as_str().unwrap_or_default().to_owned();
    assert!(line.contains("Task"), "the line names the shape: {line}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The corners `text.block` gives of the shape `id`, on the page in inches.
fn corners(w: &mut Window, id: u32) -> Vec<(f64, f64)> {
    let block = command(w, "text.block", json!({"id": id}));
    block["corners"].as_array().unwrap().iter().map(|c| (c[0].as_f64().unwrap(), c[1].as_f64().unwrap())).collect()
}

#[test]
fn the_text_block_tool_on_a_task_shows_and_drags_the_block_of_its_words() {
    let mut w = edit_window([1280.0, 900.0]);
    let id = task(&mut w);
    let page = page_of(&w);
    command(&mut w, "shape.set_text", json!({"id": id, "page": page, "text": "Draft"}));
    let label = member(&w, id);
    run_command(&mut w, "tool.text_block", json!({}));
    w.state_mut().select(&[]);
    w.rest();
    click_at(&mut w, 4.0, 5.0);
    assert_eq!(w.state().selection(), [id]);
    let before = corners(&mut w, label);
    let shown = w.state().text_block_shown().expect("the block of the Task is shown");
    for (a, b) in shown.corners.iter().zip(&before) {
        assert!((a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3, "the handles stand round the words: {:?} and {before:?}", shown.corners);
    }
    let middle = ((before[0].0 + before[2].0) / 2.0, (before[0].1 + before[2].1) / 2.0);
    crate::edit::text::editing::drag_with(&mut w, middle, (middle.0 + 0.5, middle.1 + 0.5), Modifiers::NONE);
    let after = corners(&mut w, label);
    assert!(after[0].0 - before[0].0 > 0.25 && after[0].1 - before[0].1 > 0.25, "the words moved: {before:?} to {after:?}");
    let shown = w.state().text_block_shown().expect("the block stays shown");
    assert!((shown.corners[0].0 - after[0].0).abs() < 1e-3 && (shown.corners[0].1 - after[0].1).abs() < 1e-3, "and is drawn where they are now");
    assert_eq!(w.state().ui_panics(), 0);
}
