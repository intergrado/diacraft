//! In the window: Org Chart, Organization Data, Export asks for a name and writes the people of the drawing as a workbook or a CSV file, which the wizard of Import
//! reads back. The chooser of the name is the test's own, and in the browser a test double of the page takes the file.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use diacraft_engine::data::decode_text;
use diacraft_engine::memfs;
use diacraft_ui_egui::{DiacraftApp, ExportPicker, FileHost};
use egui::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use super::org_import::{choose_table, next};
use crate::edit::text::editing::edit_window_with;
use crate::host::file_host::{Memory, Page};
use crate::support::{Rest, TempDir, Window, call, controlled_with, press, run_command};

const EXPORT: &str = "ribbon.Org Chart.OrgChartDataExport";

/// Drops a position of `master` at `(x, y)` with the name and the title given. → its id.
pub(crate) fn person(w: &mut Window, master: &str, x: f64, y: f64, name: &str, title: &str) -> u32 {
    let answer = w.state_mut().execute("shape.drop", &json!({"master": master, "page": 1, "x": x, "y": y})).unwrap();
    let id = answer["id"].as_u64().unwrap() as u32;
    for (row, value) in [("Name", name), ("Title", title)] {
        w.state_mut().execute("shapedata.set", &json!({"page": 1, "id": id, "row": row, "value": value})).unwrap();
    }
    id
}

/// An executive over two managers on page 1, and the Org Chart tab open.
fn chart(build: impl FnOnce(DiacraftApp) -> DiacraftApp) -> Window {
    let mut w = edit_window_with([1400.0, 900.0], build);
    let boss = person(&mut w, "orgchart.executive", 4.0, 9.0, "Ana Silva", "Director");
    let one = person(&mut w, "orgchart.manager", 3.0, 6.0, "Rui Costa", "Manager");
    let two = person(&mut w, "orgchart.manager", 6.0, 6.0, "Eva Lima", "Analyst");
    for report in [one, two] {
        run_command(&mut w, "orgchart.link", json!({"id": report, "manager": boss}));
    }
    run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
    w
}

/// A chooser that records the name it is offered and answers `answer`.
fn chooser(answer: Option<PathBuf>, offered: &Arc<Mutex<Vec<String>>>) -> ExportPicker {
    let offered = Arc::clone(offered);
    Arc::new(move |suggestion: String| {
        offered.lock().unwrap().push(suggestion);
        answer.clone()
    })
}

/// A chart in a window whose chooser answers `answer`. → the window and the names offered.
fn chart_with_chooser(answer: Option<PathBuf>) -> (Window, Arc<Mutex<Vec<String>>>) {
    let offered = Arc::default();
    let picker = chooser(answer, &offered);
    (chart(|app| app.with_org_people_picker(picker)), offered)
}

fn press_export(w: &mut Window) {
    press(w, EXPORT);
    w.rest();
}

/// The text of the CSV file, which is UTF-16 with its mark.
fn text(path: &Path) -> String {
    let bytes = std::fs::read(path).unwrap();
    assert_eq!(bytes.get(..2), Some(&[0xff, 0xfe][..]), "the mark of UTF-16 little-endian");
    decode_text(&bytes, None, 1 << 20).unwrap().text.into_owned()
}

/// The revision, the undo steps and whether the drawing is marked changed.
fn state_of(w: &Window) -> (u64, usize, bool) {
    let session = w.state().session();
    (session.revision(), session.history().map_or(0, |h| h.undo_len()), session.is_dirty())
}

fn said(w: &Window) -> String {
    w.state().notice().unwrap_or_default().to_owned()
}

fn description(w: &Window, label: &str) -> String {
    w.get_by_role_and_label(Role::Button, label).accesskit_node().description().unwrap_or_default().to_string()
}

#[test]
fn export_asks_for_a_name_and_writes_the_people() {
    let dir = TempDir::new("org-export");
    let file = dir.file("Team.csv");
    let (mut w, offered) = chart_with_chooser(Some(file.clone()));
    let before = state_of(&w);
    press_export(&mut w);
    assert_eq!(said(&w), "Exported Team.csv: 3 people.");
    let written = text(&file);
    let head = "Unique_ID,Calendar,Department,E-Mail,Name,Telephone,Title,Reports_To,Master_Shape\r\n";
    assert!(written.starts_with(head), "{written}");
    for name in ["Ana Silva", "Rui Costa", "Eva Lima"] {
        assert!(written.contains(name), "{name} is written: {written}");
    }
    let offered = offered.lock().unwrap();
    assert_eq!(offered.len(), 1, "one dialog");
    assert_eq!(Path::new(&offered[0]).file_name().unwrap(), "people.xlsx", "the workbook comes first: {offered:?}");
    assert_eq!(state_of(&w), before, "an export is no step and marks nothing changed");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn cancelling_the_name_writes_nothing() {
    let (mut w, offered) = chart_with_chooser(None);
    let before = state_of(&w);
    press_export(&mut w);
    assert_eq!(offered.lock().unwrap().len(), 1);
    assert!(said(&w).is_empty(), "{}", said(&w));
    assert_eq!(state_of(&w), before);
    assert!(w.state().window_state()["fileDialog"].is_null(), "the dialog is over");
}

#[test]
fn a_name_with_no_type_gets_xlsx() {
    let dir = TempDir::new("org-export-no-type");
    let (mut w, _) = chart_with_chooser(Some(dir.file("Team")));
    press_export(&mut w);
    assert!(dir.file("Team.xlsx").is_file(), "the type is added");
    assert_eq!(said(&w), "Exported Team.xlsx: 3 people.");
}

#[test]
fn a_name_of_another_type_is_refused_in_the_commands_words() {
    let dir = TempDir::new("org-export-type");
    let (mut w, _) = chart_with_chooser(Some(dir.file("Team.txt")));
    press_export(&mut w);
    assert!(said(&w).contains("must name a file that ends in .xlsx or .csv"), "{}", said(&w));
    assert!(!dir.file("Team.txt").exists() && !dir.file("Team.txt.xlsx").exists());
}

/// The dialog asks about replacing the name it was given, and the window added `.xlsx` to it: the window asks about the file with that name.
#[test]
fn a_file_that_the_added_type_would_replace_is_asked_about_first() {
    let dir = TempDir::new("org-export-replace");
    let file = dir.file("Team.xlsx");
    std::fs::write(&file, "an earlier file").unwrap();
    let (mut w, _) = chart_with_chooser(Some(dir.file("Team")));
    press_export(&mut w);
    w.get_by_label_contains("Team.xlsx");
    press(&mut w, "replace.cancel");
    w.rest();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "an earlier file", "cancelled: nothing is replaced");
    press_export(&mut w);
    press(&mut w, "replace.replace");
    w.rest();
    assert!(std::fs::read(&file).unwrap().starts_with(b"PK"), "replaced once the person says so");
    assert_eq!(said(&w), "Exported Team.xlsx: 3 people.");
}

#[test]
fn every_page_is_written_from_a_page_with_nobody_on_it() {
    let dir = TempDir::new("org-export-empty-page");
    let file = dir.file("Team.csv");
    let (mut w, offered) = chart_with_chooser(Some(file.clone()));
    run_command(&mut w, "page.add", json!({}));
    let second = w.state().session().document().unwrap().pages.get(1).unwrap().id;
    run_command(&mut w, "page.select", json!({"id": second}));
    run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
    press_export(&mut w);
    assert_eq!(said(&w), "Exported Team.csv: 3 people.");
    assert_eq!(offered.lock().unwrap().len(), 1);
    assert!(text(&file).contains("Eva Lima"));
}

#[test]
fn a_programs_path_opens_no_chooser() {
    let dir = TempDir::new("org-export-program");
    let file = dir.file("people.csv");
    let (mut w, offered) = chart_with_chooser(Some(dir.file("never.csv")));
    run_command(&mut w, "window.orgChartDo", json!({"op": "export", "path": file.to_str().unwrap()}));
    assert!(offered.lock().unwrap().is_empty());
    assert!(text(&file).contains("Rui Costa"));
    assert_eq!(said(&w), "Exported people.csv: 3 people.");
    assert!(!dir.file("never.csv").exists());
}

#[test]
fn a_programs_call_without_a_path_opens_no_dialog() {
    let offered: Arc<Mutex<Vec<String>>> = Arc::default();
    let picker = chooser(None, &offered);
    let (mut w, tx) = controlled_with(move |app| app.with_org_people_picker(picker));
    call(&mut w, &tx, "engine.execute", json!({"command": "file.new", "params": {}})).unwrap();
    call(&mut w, &tx, "engine.execute", json!({"command": "shape.drop", "params": {"master": "orgchart.manager", "page": 1, "x": 3.0, "y": 6.0}}))
        .unwrap();
    let error = call(&mut w, &tx, "engine.execute", json!({"command": "window.orgChartDo", "params": {"op": "export"}})).unwrap_err();
    assert!(error.contains("a program's call opens no file dialog: give a `path`"), "{error}");
    assert!(offered.lock().unwrap().is_empty());
}

#[test]
fn export_is_live_with_a_chooser_and_greyed_without_one() {
    let (mut live, _) = chart_with_chooser(None);
    live.rest();
    assert!(live.state().element(EXPORT).unwrap().enabled);
    assert!(!description(&live, "Export").contains("Not available yet"), "{}", description(&live, "Export"));

    let mut quiet = chart(|app| app);
    quiet.rest();
    assert!(!quiet.state().element(EXPORT).unwrap().enabled, "a build with no file dialog greys it");
    let said = description(&quiet, "Export");
    assert!(said.contains("There is no file dialog in this build") && !said.contains("Not available yet"), "{said}");
}

fn browser_chart(page: &Arc<Page>) -> Window {
    let host: Arc<dyn FileHost> = Arc::clone(page) as Arc<dyn FileHost>;
    chart(move |app| app.with_file_host(host))
}

#[test]
fn in_the_browser_export_downloads_the_file_once() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = browser_chart(&page);
    press_export(&mut w);
    assert_eq!(page.delivered_names(), ["people.xlsx"], "handed over once");
    assert_eq!(memfs::entries(), 0, "and let go");
    assert_eq!(said(&w), "Exported people.xlsx: 3 people. Your browser has downloaded the file.");
}

#[test]
fn in_a_browser_that_names_files_export_writes_where_the_person_chose() {
    let _memory = Memory::on();
    let page = Page::naming();
    page.save_names.lock().unwrap().push_back(Some("Org.csv".to_owned()));
    let mut w = browser_chart(&page);
    press_export(&mut w);
    assert_eq!(page.delivered_names(), ["Org.csv"]);
    assert_eq!(page.delivered()[0].1.get(..2), Some(&[0xff, 0xfe][..]), "the browser downloads the file as UTF-16");
    assert_eq!(memfs::entries(), 0);
}

/// Export and then Import: the wizard recognises the headings by itself, and the chart it makes is the chart that was exported.
#[test]
fn the_wizard_reads_what_export_wrote() {
    let dir = TempDir::new("org-export-wizard");
    let file = dir.file("Team.csv");
    let (mut w, _) = chart_with_chooser(Some(file.clone()));
    press_export(&mut w);
    let written = text(&file);

    // The wizard reads the file as it was written, not a copy of its text.
    let (mut read, _) = choose_table(&dir, "Read.csv", std::fs::read(&file).unwrap(), true);
    next(&mut read);
    next(&mut read);
    read.get_by_label("3 employees across 1 page.");
    next(&mut read);
    let again = dir.file("Again.csv");
    let answer: Value = read.state_mut().execute("orgchart.export", &json!({"path": again.to_str().unwrap()})).unwrap();
    assert_eq!(answer["positions"], 3, "{answer}");
    assert_eq!(people_and_lines(&text(&again)), people_and_lines(&written), "the same people and lines");
}

/// Unique_ID, Name, Title and Reports_To of each record: who is there and who manages whom.
fn people_and_lines(csv: &str) -> Vec<String> {
    csv.lines().skip(1).map(|line| line.split(',').collect::<Vec<_>>()).map(|c| [c[0], c[4], c[6], c[7]].join(",")).collect()
}
