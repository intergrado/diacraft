//! The question about one stencil: Close on its title's menu, and Edit Stencil turned off, with unsaved changes.

use std::path::Path;

use diacraft_engine::Session;
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use super::{Asked, draw_a_box, heading, master_heading, new_master, press_to_the_end, stencil_unsaved, unsaved_stencil, window};
use crate::stencils::stencil_files::title_menu;
use crate::support::{Rest, TempDir, Window, run_command};

/// Whether `stencil.list` lists the stencil `id`, and whether it is open for editing.
fn listed(w: &mut Window, id: &str) -> Option<bool> {
    let list = w.state_mut().execute("stencil.list", &json!({})).unwrap();
    list["stencils"].as_array().unwrap().iter().find(|s| s["id"] == id).map(|s| s["editable"] == true)
}

/// How many masters the stencil file at `path` holds, as another session reads it.
fn masters_in(path: &Path) -> usize {
    let mut other = Session::new();
    other.execute("file.new", &json!({})).unwrap();
    let opened = other.execute("stencil.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    opened["masters"].as_array().map_or(0, Vec::len)
}

/// The stencil "Mine", with a file of one master at `path`, open for editing and with one more master that is not saved. → its id.
fn mine_with_a_change(w: &mut Window, path: &Path) -> String {
    let id = unsaved_stencil(w);
    run_command(w, "stencil.save_as", json!({"stencil": id, "path": path.to_str().unwrap()}));
    new_master(w, Some(&id));
    id
}

fn says(w: &Window, words: &str) {
    w.get_by_label(&format!("{words} Changes that are not saved will be lost."));
}

#[test]
fn close_on_a_changed_stencil_asks_and_cancel_keeps_it_with_its_changes() {
    let mut w = window(None, &Asked::default());
    let id = unsaved_stencil(&mut w);
    title_menu(&mut w, "Stencil1", "close");
    heading(&w, "Stencil1");
    says(&w, "The stencil is closing.");
    press_to_the_end(&mut w, "prompt.cancel");
    assert!(!w.state().prompt_open());
    assert_eq!(listed(&mut w, &id), Some(true));
    assert!(stencil_unsaved(&mut w, &id));
}

#[test]
fn dont_save_closes_the_stencil_and_writes_nothing() {
    let dir = TempDir::new("closing-one-discard");
    let mut w = window(Some(dir.path().to_path_buf()), &Asked::default());
    let id = unsaved_stencil(&mut w);
    title_menu(&mut w, "Stencil1", "close");
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_eq!(listed(&mut w, &id), None);
    assert!(w.state().element("shapes.stencil.Stencil1").is_none());
    assert!(!dir.file("Stencil1.diacraft-stencil").exists());
}

#[test]
fn save_writes_the_stencil_and_then_closes_it() {
    let dir = TempDir::new("closing-one-save");
    let asked = Asked::default();
    let mut w = window(Some(dir.path().to_path_buf()), &asked);
    let id = unsaved_stencil(&mut w);
    title_menu(&mut w, "Stencil1", "close");
    press_to_the_end(&mut w, "prompt.save");
    assert_eq!(asked.lock().unwrap().len(), 1);
    assert_eq!(masters_in(&dir.file("Stencil1.diacraft-stencil")), 1);
    assert_eq!(listed(&mut w, &id), None);
}

#[test]
fn edit_stencil_off_asks_and_cancel_keeps_the_editing() {
    let dir = TempDir::new("closing-one-end-cancel");
    let file = dir.file("Mine.diacraft-stencil");
    let mut w = window(None, &Asked::default());
    let id = mine_with_a_change(&mut w, &file);
    title_menu(&mut w, "Mine", "edit");
    heading(&w, "Mine");
    says(&w, "Edit Stencil is being turned off.");
    press_to_the_end(&mut w, "prompt.cancel");
    assert_eq!(listed(&mut w, &id), Some(true));
    assert!(stencil_unsaved(&mut w, &id));
}

#[test]
fn edit_stencil_off_with_dont_save_ends_the_editing_and_leaves_the_file() {
    let dir = TempDir::new("closing-one-end-discard");
    let file = dir.file("Mine.diacraft-stencil");
    let mut w = window(None, &Asked::default());
    let id = mine_with_a_change(&mut w, &file);
    title_menu(&mut w, "Mine", "edit");
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_eq!(listed(&mut w, &id), Some(false), "it stays, open to read only");
    assert_eq!(masters_in(&file), 1, "the change is dropped");
}

#[test]
fn edit_stencil_off_with_save_writes_and_then_ends_the_editing() {
    let dir = TempDir::new("closing-one-end-save");
    let file = dir.file("Mine.diacraft-stencil");
    let mut w = window(None, &Asked::default());
    let id = mine_with_a_change(&mut w, &file);
    title_menu(&mut w, "Mine", "edit");
    press_to_the_end(&mut w, "prompt.save");
    assert_eq!(listed(&mut w, &id), Some(false));
    assert_eq!(masters_in(&file), 2);
}

#[test]
fn a_changed_master_window_of_the_stencil_is_asked_about_first_and_cancel_keeps_both() {
    let dir = TempDir::new("closing-one-master-window");
    let file = dir.file("Mine.diacraft-stencil");
    let mut w = window(None, &Asked::default());
    let id = unsaved_stencil(&mut w);
    let (master, name) = new_master(&mut w, Some(&id));
    run_command(&mut w, "stencil.save_as", json!({"stencil": id, "path": file.to_str().unwrap()}));
    run_command(&mut w, "master.edit", json!({"stencil": id, "master": master}));
    draw_a_box(&mut w);
    run_command(&mut w, "document.activate", json!({"document": "drawing"}));
    title_menu(&mut w, "Mine", "close");
    master_heading(&w, &format!("{name} (Mine)"));
    press_to_the_end(&mut w, "prompt.cancel");
    assert_eq!(listed(&mut w, &id), Some(true));
    let open = w.state_mut().execute("document.list", &json!({})).unwrap();
    assert!(open["documents"].as_array().unwrap().iter().any(|d| d["id"] == Value::String("master:1".to_owned())), "the window is kept");
    w.rest();
    title_menu(&mut w, "Mine", "close");
    press_to_the_end(&mut w, "prompt.save");
    heading(&w, "Mine");
    press_to_the_end(&mut w, "prompt.save");
    assert_eq!(listed(&mut w, &id), None);
}
