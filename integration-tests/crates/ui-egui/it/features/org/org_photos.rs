//! In the window: Org Chart, Picture, Insert Picture, Multiple Pictures asks for a folder, puts each picture on the person whose name its file bears and says who got none.
//! The chooser of the folder is the test's own, and in the browser a test double of the page stands in.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};

use diacraft_ui_egui::{DiacraftApp, FileHost, FolderPicker};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use super::org_people::person;
use crate::edit::text::editing::edit_window_with;
use crate::host::file_host::{Memory, Page};
use crate::support::{Rest, TempDir, Window, call, controlled_with, press, run_command};

const INSERT: &str = "ribbon.Org Chart.OrgChartPictureInsert";
const EXPORT: &str = "ribbon.Org Chart.OrgChartDataExport";
const ROW: &str = "menu.OrgChartPictureInsertMultiple";

const SAID: &str = "3 people got a picture. No picture for 1: Eva Lima. 1 file could not be read.";

/// Two positions named Ana Silva, one Rui Costa, one Eva Lima and one with no name, and the Org Chart tab open. → the window and the ids of the positions.
fn chart(build: impl FnOnce(DiacraftApp) -> DiacraftApp) -> (Window, Vec<u32>) {
    let mut w = edit_window_with([1400.0, 900.0], build);
    let mut ids = vec![
        person(&mut w, "orgchart.executive", 4.0, 9.0, "Ana Silva", "Director"),
        person(&mut w, "orgchart.manager", 2.0, 6.0, "Ana Silva", "Manager"),
        person(&mut w, "orgchart.manager", 4.0, 6.0, "Rui Costa", "Manager"),
        person(&mut w, "orgchart.manager", 6.0, 6.0, "Eva Lima", "Analyst"),
    ];
    ids.push(person(&mut w, "orgchart.manager", 8.0, 6.0, "", ""));
    run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
    (w, ids)
}

fn picture() -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, 12, 12);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&[150u8; 12 * 12 * 4]).unwrap();
    out
}

/// A folder with a picture for Ana Silva and Rui Costa, a file of another letter case, one of nobody, one of Eva Lima that is no picture, and one of hers in a sub-folder.
fn folder() -> TempDir {
    let dir = TempDir::new("org-photos");
    for name in ["Ana Silva.png", "ana silva.jpg", "Rui Costa.PNG", "Nobody.png"] {
        std::fs::write(dir.file(name), picture()).unwrap();
    }
    std::fs::write(dir.file("Eva Lima.png"), "not a picture").unwrap();
    std::fs::write(dir.file("notes.txt"), "Eva Lima").unwrap();
    std::fs::create_dir(dir.file("sub")).unwrap();
    std::fs::write(dir.file("sub").join("Eva Lima.png"), picture()).unwrap();
    dir
}

/// A chooser that counts its calls and answers `answer`.
fn chooser(answer: Option<PathBuf>, calls: &Arc<AtomicUsize>) -> FolderPicker {
    let calls = Arc::clone(calls);
    Arc::new(move || {
        calls.fetch_add(1, Ordering::SeqCst);
        answer.clone()
    })
}

fn chart_with_chooser(answer: Option<PathBuf>) -> (Window, Vec<u32>, Arc<AtomicUsize>) {
    let calls = Arc::default();
    let picker = chooser(answer, &calls);
    let (w, ids) = chart(|app| app.with_folder_picker(picker));
    (w, ids, calls)
}

fn open_menu(w: &mut Window) {
    press(w, INSERT);
    w.rest();
}

fn choose_row(w: &mut Window) {
    open_menu(w);
    press(w, ROW);
    w.rest();
}

fn said(w: &Window) -> String {
    w.state().notice().unwrap_or_default().to_owned()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// Whether each position of `ids` has a picture.
fn pictured(w: &mut Window, ids: &[u32]) -> Vec<bool> {
    run_command(w, "edit.select", json!({"ids": ids}));
    w.rest();
    let state = w.state().window_state();
    let selected: &[Value] = state["orgChart"]["selected"].as_array().map_or(&[], Vec::as_slice);
    ids.iter().map(|id| selected.iter().any(|one| one["id"] == json!(id) && one["picture"]["has"] == json!(true))).collect()
}

#[test]
fn the_menu_row_puts_the_pictures_of_the_chosen_folder_on_the_people() {
    let dir = folder();
    let (mut w, ids, calls) = chart_with_chooser(Some(dir.path().to_path_buf()));
    let before = undo_steps(&w);
    choose_row(&mut w);
    assert_eq!(calls.load(Ordering::SeqCst), 1, "one dialog");
    assert_eq!(said(&w), SAID);
    assert_eq!(undo_steps(&w), before + 1, "one step for all of them");
    assert_eq!(pictured(&mut w, &ids), [true, true, true, false, false]);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(pictured(&mut w, &ids), [false; 5], "one undo takes them all away");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn cancelling_the_folder_changes_nothing() {
    let (mut w, ids, calls) = chart_with_chooser(None);
    let before = undo_steps(&w);
    choose_row(&mut w);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(said(&w).is_empty(), "{}", said(&w));
    assert_eq!(undo_steps(&w), before);
    assert!(w.state().window_state()["fileDialog"].is_null(), "the dialog is over");
    assert_eq!(pictured(&mut w, &ids), [false; 5]);
}

#[test]
fn a_folder_with_no_file_of_a_person_says_so() {
    let dir = TempDir::new("org-photos-none");
    std::fs::write(dir.file("Nobody.png"), picture()).unwrap();
    let (mut w, _ids, _calls) = chart_with_chooser(Some(dir.path().to_path_buf()));
    let before = undo_steps(&w);
    choose_row(&mut w);
    assert_eq!(said(&w), "No file in this folder has the name of a person of this chart.");
    assert_eq!(undo_steps(&w), before, "nothing changed, so there is no step");
}

#[test]
fn a_programs_path_opens_no_chooser_and_is_answered_in_the_status_bar() {
    let dir = folder();
    let (mut w, _ids, calls) = chart_with_chooser(None);
    run_command(&mut w, "window.orgChartDo", json!({"op": "pictures", "path": dir.path().to_str().unwrap()}));
    w.rest();
    assert_eq!(calls.load(Ordering::SeqCst), 0, "no dialog");
    assert_eq!(said(&w), SAID);
}

#[test]
fn a_programs_call_without_a_path_opens_no_dialog() {
    let calls = Arc::default();
    let picker = chooser(None, &calls);
    let (mut w, tx) = controlled_with(move |app| app.with_folder_picker(picker));
    call(&mut w, &tx, "engine.execute", json!({"command": "file.new", "params": {}})).unwrap();
    call(&mut w, &tx, "engine.execute", json!({"command": "shape.drop", "params": {"master": "orgchart.manager", "page": 1, "x": 3.0, "y": 6.0}}))
        .unwrap();
    let error = call(&mut w, &tx, "engine.execute", json!({"command": "window.orgChartDo", "params": {"op": "pictures"}})).unwrap_err();
    assert!(error.contains("a program's call opens no file dialog: give a `path`"), "{error}");
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn while_the_folder_dialog_is_open_no_other_file_dialog_opens() {
    let (release, held) = channel::<()>();
    let held = Mutex::new(held);
    let picker: FolderPicker = Arc::new(move || {
        // Answers Cancel once the test lets go.
        let _ = held.lock().unwrap().recv();
        None
    });
    let (mut w, _ids) = chart(|app| app.with_folder_picker(picker).with_org_people_picker(Arc::new(|_: String| None)));
    open_menu(&mut w);
    press(&mut w, ROW);
    w.rest_holding();
    assert_eq!(w.state().window_state()["fileDialog"], "pictureFolder");
    assert!(!w.state().element(EXPORT).unwrap().enabled, "Export waits for the folder");
    drop(release);
    w.rest();
    assert!(w.state().window_state()["fileDialog"].is_null());
    assert!(w.state().element(EXPORT).unwrap().enabled);
}

#[test]
fn a_build_with_no_folder_dialog_greys_the_row() {
    let (mut w, _ids) = chart(|app| app);
    open_menu(&mut w);
    assert!(!w.state().element(ROW).unwrap().enabled);
}

#[test]
fn in_the_browser_the_row_is_greyed_and_says_why() {
    let _memory = Memory::on();
    let page = Page::new();
    let host: Arc<dyn FileHost> = Arc::clone(&page) as Arc<dyn FileHost>;
    let calls = Arc::default();
    let picker = chooser(None, &calls);
    let (mut w, _ids) = chart(move |app| app.with_file_host(host).with_folder_picker(picker));
    open_menu(&mut w);
    assert!(!w.state().element(ROW).unwrap().enabled);
    let described = w.get_by_label("Multiple Pictures...").accesskit_node().description().unwrap_or_default().to_string();
    let why = "browser cannot open a folder: Insert Picture puts on one at a time";
    assert!(described.contains(why) && !described.contains("Not available yet"), "{described}");
}
