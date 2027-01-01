//! New and Open put the drawing in a tab of its own: every way to a drawing leaves the one on view open with its changes and asks nothing, the start's untouched drawing gives way, a file
//! that is open already goes to its tab, and what a program sends replaces the drawing in front as before.

mod programs;
mod settings;
mod stencils;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use diacraft_engine::Session;
use diacraft_engine::prefs::RecentStore;
use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::recent_menu::{RowAction, Said};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{DiacraftApp, DocumentOpens, FilePicker, start_session};
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::text::editing::{key, key_without_waiting};
use crate::files::saving::ctrl;
use crate::support::{Rest, TempDir, Window, fast_window, press, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];

/// The most drawings that can be open.
const MOST: usize = 20;

/// Every way to a drawing, by each control that sends it.
const ROWS: &[Row] = &[
    ("New", "Ctrl+N", |w, _, _| key(w, Key::N, ctrl()), "Drawing2"),
    ("New", "the Blank drawing tile", |w, _, _| press_in_the_file_view(w, "backstage.tile.blank"), "Drawing2"),
    ("New", "New in the search box", new_by_the_search, "Drawing2"),
    ("Template", "Create of a template", |w, _, _| create_from(w, "basic_flowchart"), "Drawing2"),
    ("Sample", "Open of a sample", |w, _, _| open_the_sample(w), "Drawing2"),
    ("FinishWizard", "Finish of a setup", finish_a_setup, "Drawing2"),
    ("Open", "the Open dialog", |w, _, _| open_by_the_dialog(w), "plan.diacraft"),
    ("Open", "a file dropped on the window", drop_it, "plan.diacraft"),
    ("Open", "a file the desktop hands over", hand_it_over, "plan.diacraft"),
    ("OpenRecent", "a row of the recent drawings", |w, _, _| press_in_the_file_view(w, "home.recent.row.0"), "plan.diacraft"),
    ("OpenRecent", "Open on that row's menu", |w, plan, _| row_action(w, plan, RowAction::Open), "plan.diacraft"),
    ("OpenCopy", "Open a copy on that row's menu", |w, plan, _| row_action(w, plan, RowAction::OpenCopy), "Copy of plan.diacraft"),
];

/// The words of the status bar for a file that is in a tab already.
const OPEN_ALREADY: &str = "plan.diacraft is open already.";

/// A control of a person that ends in one way to a drawing: the name of the way (`Then`), the control, what it is done with, and the name of the drawing that comes.
type Row = (&'static str, &'static str, fn(&mut Window, &Path, &DocumentOpens), &'static str);

/// The open drawings in the order of the row: the title of each, and whether it has changes that are not saved.
pub(crate) fn drawings(w: &Window) -> Vec<(String, bool)> {
    let state = w.state().window_state();
    let list = state["drawings"]["list"].as_array().unwrap();
    list.iter().map(|drawing| (drawing["title"].as_str().unwrap().to_owned(), drawing["unsaved"].as_bool().unwrap())).collect()
}

pub(crate) fn titles(w: &Window) -> Vec<String> {
    drawings(w).into_iter().map(|(title, _)| title).collect()
}

/// The number of the drawing in front.
fn front(w: &Window) -> u64 {
    w.state().window_state()["drawings"]["active"].as_u64().unwrap()
}

/// The shapes on the first page of the open drawing `number`, in front or behind.
pub(crate) fn shapes(w: &Window, number: u64) -> usize {
    w.state().session_numbered(number).unwrap().document().unwrap().pages.get(0).unwrap().shapes.len()
}

fn change(w: &mut Window) {
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
}

/// Opens empty drawings beside the others until no more can be open.
pub(crate) fn fill_up(w: &mut Window) {
    while titles(w).len() < MOST {
        w.state_mut().open_beside(landscape_session()).unwrap();
    }
    w.rest();
}

/// Closes the drawing in front with its changes, which makes room for one.
pub(crate) fn close_the_front(w: &mut Window) {
    run_command(w, "window.closeDrawing", json!({"discard": true}));
}

/// Saves a drawing with `count` shapes as `dir/name`. → its path.
fn saved(dir: &TempDir, name: &str, count: usize) -> PathBuf {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    for place in 0..count {
        session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 2.0 + place as f64, "y": 3.0})).unwrap();
    }
    let path = dir.file(name);
    session.execute("file.save_as", &json!({"path": path})).unwrap();
    path
}

fn window(app: DiacraftApp) -> Window {
    let mut w = fast_window(app.with_inline_pictures(bundled_drawer()), SIZE);
    w.rest();
    w
}

/// A window on `session` whose Open dialog answers `plan`, whose list of recent drawings holds it, and which takes what `opens` is given.
fn window_near(session: Session, plan: &Path, opens: &DocumentOpens) -> Window {
    let mut recent = RecentStore::in_memory();
    recent.add(plan).unwrap();
    let answer = plan.to_path_buf();
    let picker: FilePicker = Arc::new(move || Some(answer.clone()));
    let app = DiacraftApp::new(session, None).with_file_picker(picker).with_recent(recent);
    window(app.with_document_opens(opens.clone(), &egui::Context::default()))
}

fn open_by_the_dialog(w: &mut Window) {
    key_without_waiting(w, Key::F12, ctrl());
    w.rest();
}

fn new_by_the_search(w: &mut Window, _: &Path, _: &DocumentOpens) {
    let listed = w.state_mut().execute("window.search", &json!({"query": "new drawing"})).unwrap();
    w.rest();
    let row = listed["rows"].as_array().unwrap().iter().position(|row| row["id"] == "file.new").expect("New has a row");
    run_command(w, "window.search", json!({"run": row}));
}

/// Presses the control `name` of the File view's Home page.
fn press_in_the_file_view(w: &mut Window, name: &str) {
    run_command(w, "window.backstage", json!({"page": "Home"}));
    press(w, name);
}

fn drop_it(w: &mut Window, plan: &Path, opens: &DocumentOpens) {
    opens.push_dropped(plan);
    w.step();
}

fn hand_it_over(w: &mut Window, plan: &Path, opens: &DocumentOpens) {
    opens.push(plan);
    w.step();
}

/// Create on the detail of the template `id`.
fn create_from(w: &mut Window, id: &str) {
    run_command(w, "window.templateDetail", json!({"template": id}));
    press(w, "backstage.detail.create");
}

fn open_the_sample(w: &mut Window) {
    run_command(w, "window.sampleDetail", json!({"sample": "order_process"}));
    press(w, "backstage.sample.open");
}

fn finish_a_setup(w: &mut Window, _: &Path, _: &DocumentOpens) {
    create_from(w, "organization_chart_wizard");
    w.get_by_label("Start with an empty chart").click();
    w.rest();
    press(w, "wizard.finish");
}

fn row_action(w: &mut Window, plan: &Path, action: RowAction) {
    let ctx = w.ctx.clone();
    w.state_mut().run_row_action(&ctx, plan.to_str().unwrap(), action);
}

/// A changed drawing is on view, and a person goes to another by each control there is: nothing is asked, the new drawing is in front in a second tab, and the first is still open behind it,
/// changed, with its undo.
#[test]
fn every_way_to_a_drawing_keeps_the_one_on_view() {
    let dir = TempDir::new("open-every-way");
    let plan = saved(&dir, "plan.diacraft", 2);
    let mut missing: Vec<&str> = DiacraftApp::ways_to_a_drawing().to_vec();
    missing.retain(|way| !ROWS.iter().any(|(row, ..)| row == way));
    assert!(missing.is_empty(), "no control is listed for {missing:?}");
    for (_, control, act, title) in ROWS {
        let opens = DocumentOpens::default();
        let mut w = window_near(landscape_session(), &plan, &opens);
        change(&mut w);
        act(&mut w, &plan, &opens);
        w.rest();
        assert!(!w.state().prompt_open(), "{control}: nothing is asked");
        assert_eq!(drawings(&w), [("Drawing1".to_owned(), true), ((*title).to_owned(), false)], "{control}");
        assert_eq!((front(&w), shapes(&w, 1)), (2, 1), "{control}: the new one is in front, and the first is as it was");
        assert!(w.state().window_state()["backstage"].is_null(), "{control}: the File view is closed");
        w.state_mut().execute_behind(1, "edit.undo", &json!({})).unwrap();
        assert_eq!(shapes(&w, 1), 0, "{control}: its undo is whole");
        assert_eq!(w.state().ui_panics(), 0, "{control}");
    }
}

/// The drawing of the start, which nobody touched, leaves no tab beside the one that comes, by any way to it.
#[test]
fn the_untouched_start_drawing_gives_way() {
    let dir = TempDir::new("open-over-start");
    let plan = saved(&dir, "plan.diacraft", 2);
    for (_, control, act, title) in ROWS {
        let opens = DocumentOpens::default();
        let mut w = window_near(start_session(), &plan, &opens);
        act(&mut w, &plan, &opens);
        w.rest();
        assert_eq!(drawings(&w), [((*title).to_owned(), false)], "{control}");
        assert_eq!(front(&w), 1, "{control}: it is the start's tab");
    }
}

#[test]
fn with_one_shape_it_stays() {
    let mut w = window(DiacraftApp::new(start_session(), None));
    change(&mut w);
    key(&mut w, Key::N, ctrl());
    assert_eq!(drawings(&w), [("Drawing1".to_owned(), true), ("Drawing2".to_owned(), false)]);
    // A drawing that a person made is not the start's: another New comes beside it.
    key(&mut w, Key::N, ctrl());
    assert_eq!(titles(&w), ["Drawing1", "Drawing2", "Drawing3"], "each new drawing takes the next number");
}

/// A window whose Open dialog answers what `answer` holds, on the changed drawing of `plan` with a new drawing in front of it.
fn plan_behind(plan: &Path, answer: PathBuf) -> Window {
    let asked_again = AtomicBool::new(false);
    let plan = plan.to_path_buf();
    let picker: FilePicker = Arc::new(move || Some(if asked_again.swap(true, Ordering::SeqCst) { answer.clone() } else { plan.clone() }));
    let mut w = window(DiacraftApp::new(start_session(), None).with_file_picker(picker));
    open_by_the_dialog(&mut w);
    change(&mut w);
    key(&mut w, Key::N, ctrl());
    assert_eq!(drawings(&w), [("plan.diacraft".to_owned(), true), ("Drawing2".to_owned(), false)]);
    w
}

#[test]
fn a_file_that_is_open_goes_to_its_tab() {
    let dir = TempDir::new("open-again");
    let plan = saved(&dir, "plan.diacraft", 2);
    std::fs::create_dir(dir.file("sub")).unwrap();
    let other_ways = [plan.clone(), dir.path().join("sub").join("..").join("plan.diacraft")];
    #[cfg(unix)]
    let other_ways = {
        std::os::unix::fs::symlink(&plan, dir.file("link.diacraft")).unwrap();
        [&other_ways[..], &[dir.file("link.diacraft")]].concat()
    };
    for path in other_ways {
        let mut w = plan_behind(&plan, path.clone());
        open_by_the_dialog(&mut w);
        assert_eq!(drawings(&w), [("plan.diacraft".to_owned(), true), ("Drawing2".to_owned(), false)], "{}", path.display());
        assert_eq!((front(&w), shapes(&w, 1)), (1, 3), "{}: its tab is in front, with the change", path.display());
        assert_eq!(w.state().notice(), Some(OPEN_ALREADY), "{}", path.display());
    }
}

/// A copy and a drawing made from a template file are new drawings, however often the file is open.
#[test]
fn a_copy_and_a_new_drawing_from_a_template_file_always_get_a_tab() {
    let dir = TempDir::new("open-copy-again");
    let (plan, house) = (saved(&dir, "plan.diacraft", 2), saved(&dir, "house.diacraft-template", 1));
    let mut w = plan_behind(&plan, house);
    row_action(&mut w, &plan, RowAction::OpenCopy);
    w.rest();
    let said = w.state().recent_said().map(Said::words).unwrap_or_default().to_owned();
    assert!(said.contains("has changes that are not saved"), "a copy of the changed file would not be what the person sees: {said}");
    run_command(&mut w, "window.showView", json!({"view": 1}));
    run_command(&mut w, "file.save", json!({}));
    row_action(&mut w, &plan, RowAction::OpenCopy);
    w.rest();
    assert_eq!(titles(&w), ["plan.diacraft", "Drawing2", "Copy of plan.diacraft"]);
    for _ in 0..2 {
        open_by_the_dialog(&mut w);
    }
    assert_eq!(titles(&w), ["plan.diacraft", "Drawing2", "Copy of plan.diacraft", "Drawing3", "Drawing4"]);
}

#[test]
fn a_file_that_cannot_be_read_leaves_no_tab() {
    let dir = TempDir::new("open-damaged");
    let damaged = dir.file("damaged.vsdx");
    std::fs::write(&damaged, b"PK\x03\x04 and nothing of a package").unwrap();
    let opens = DocumentOpens::default();
    let mut w = window_near(landscape_session(), &damaged, &opens);
    change(&mut w);
    open_by_the_dialog(&mut w);
    assert_eq!(drawings(&w), [("Drawing1".to_owned(), true)]);
    let said = w.state().open_error().unwrap().to_owned();
    assert!(said.starts_with("damaged.vsdx") && said.ends_with("The drawing that was open is still open."), "{said}");
}

/// A template that the engine refuses leaves no tab, and its words are shown over the File view that the person chose it in.
#[test]
fn a_new_drawing_that_is_refused_leaves_no_tab() {
    let dir = TempDir::new("open-refused-template");
    let gone = dir.file("gone.diacraft-template");
    let mut w = window(DiacraftApp::new(landscape_session(), None));
    change(&mut w);
    let refused = w.state_mut().execute("window.openDrawing", &json!({"template": gone})).unwrap_err().to_string();
    assert!(refused.contains("file.new"), "{refused}");
    assert_eq!(drawings(&w), [("Drawing1".to_owned(), true)]);
}

#[test]
fn cancel_leaves_no_tab() {
    let dir = TempDir::new("open-cancel");
    let plan = saved(&dir, "plan.diacraft", 2);
    for by_escape in [false, true] {
        let opens = DocumentOpens::default();
        let mut w = window_near(landscape_session(), &plan, &opens);
        change(&mut w);
        let ctx = w.ctx.clone();
        w.state_mut().hold_readings();
        w.state_mut().open_path(&ctx, plan.clone());
        w.step();
        w.step();
        assert_eq!(w.state().opening_now().map(|(name, _)| name), Some("plan.diacraft"));
        if by_escape {
            key_without_waiting(&mut w, Key::Escape, Modifiers::NONE);
        } else {
            press(&mut w, "opening.cancel");
        }
        assert!(w.state().opening_now().is_none());
        w.state_mut().let_readings_go();
        w.rest();
        assert_eq!(drawings(&w), [("Drawing1".to_owned(), true)], "escape: {by_escape}");
        assert_eq!(w.state().notice(), Some("Canceled opening plan.diacraft."));
    }
}

/// A drawing opened while a picture of another is being written: the export ends with its own name, and writes the drawing it began with.
#[test]
fn an_export_under_way_ends_with_its_own_name() {
    let dir = TempDir::new("open-during-export");
    let plan = saved(&dir, "plan.diacraft", 2);
    let target = dir.file("first.svg");
    let (hold, answer) = (diacraft_ui_egui::PreviewHold::closed(), target.clone());
    let (held, opens) = (Arc::clone(&hold), DocumentOpens::default());
    let app = DiacraftApp::new(landscape_session(), None).with_export_hold(held).with_export_picker(Arc::new(move |_| Some(answer.clone())));
    let mut w = window(app.with_document_opens(opens.clone(), &egui::Context::default()));
    change(&mut w);
    let ctx = w.ctx.clone();
    w.state_mut().export_dialog(&ctx);
    crate::files::open::step_until(&mut w, 30, "the export", |w| w.state().exporting_now());
    opens.push(&plan);
    crate::files::open::step_until(&mut w, 30, "the open", |w| titles(w) == ["Drawing1", "plan.diacraft"]);
    assert!(w.state().exporting_now() && !target.exists());
    hold.open();
    w.rest();
    assert!(target.exists());
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert!(said.starts_with("Exported first.svg."), "{said}");
    assert_eq!((front(&w), titles(&w)), (2, vec!["Drawing1".to_owned(), "plan.diacraft".to_owned()]));
}

#[test]
fn three_dropped_drawings_are_three_tabs() {
    let dir = TempDir::new("open-three");
    let paths: Vec<PathBuf> = (1..=3).map(|count| saved(&dir, &format!("{count}.diacraft"), count)).collect();
    let opens = DocumentOpens::default();
    let mut w = window_near(landscape_session(), &paths[0], &opens);
    change(&mut w);
    for path in &paths {
        opens.push_dropped(path);
    }
    crate::files::open::step_until(&mut w, 30, "the three drawings", |w| titles(w).len() == 4);
    w.rest();
    let expected = ["Drawing1", "1.diacraft", "2.diacraft", "3.diacraft"];
    assert_eq!(titles(&w), expected, "in the order dropped");
    assert_eq!((2..=4).map(|number| shapes(&w, number)).collect::<Vec<_>>(), [1, 2, 3]);
    assert_eq!(front(&w), 4, "the last is in front");
    // A program's drop does what a person's does.
    let mut w = window(DiacraftApp::new(landscape_session(), None));
    change(&mut w);
    let answer = w.state_mut().execute("window.dropFiles", &json!({"paths": paths})).unwrap();
    w.rest();
    assert_eq!((answer["opened"].as_array().unwrap().len(), titles(&w)), (3, expected.map(str::to_owned).to_vec()), "{answer}");
}

#[test]
fn the_twenty_first_is_refused_in_words() {
    const WORDS: &str = "20 drawings are open. Close one to open another.";
    let dir = TempDir::new("open-twenty");
    let (plan, other) = (saved(&dir, "plan.diacraft", 2), saved(&dir, "other.diacraft", 1));
    let opens = DocumentOpens::default();
    let mut w = window_near(start_session(), &plan, &opens);
    open_by_the_dialog(&mut w);
    fill_up(&mut w);
    key(&mut w, Key::N, ctrl());
    assert_eq!((w.state().open_error(), titles(&w).len()), (Some(WORDS), MOST));
    w.state_mut().dismiss_open_error();
    opens.push_dropped(&other);
    w.step();
    w.rest();
    assert_eq!((w.state().open_error(), titles(&w).len()), (Some(format!("other.diacraft was not opened. {WORDS}").as_str()), MOST));
    w.state_mut().dismiss_open_error();
    // A file that is open needs no room.
    open_by_the_dialog(&mut w);
    assert_eq!((w.state().open_error(), front(&w)), (None, 1));
    // And a drawing closed makes some.
    run_command(&mut w, "window.closeDrawing", json!({"drawing": MOST}));
    key(&mut w, Key::N, ctrl());
    assert_eq!((w.state().open_error(), titles(&w).len()), (None, MOST));
}

/// A file read while a program changes the start's untouched drawing: the change is kept, and the file has a tab beside it.
#[test]
fn a_change_made_while_the_file_is_read_keeps_the_start_and_the_file_opens_beside_it() {
    let dir = TempDir::new("open-changed-meanwhile");
    let plan = saved(&dir, "plan.diacraft", 2);
    let mut w = window(DiacraftApp::new(start_session(), None));
    let ctx = w.ctx.clone();
    w.state_mut().hold_readings();
    w.state_mut().open_path(&ctx, plan);
    w.step();
    change_now(&mut w);
    w.state_mut().let_readings_go();
    w.rest();
    assert_eq!(drawings(&w), [("Drawing1".to_owned(), true), ("plan.diacraft".to_owned(), false)]);
    assert_eq!(w.state().open_error(), None);
}

/// A change of the drawing in front with no frame after it.
fn change_now(w: &mut Window) -> Value {
    w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap()
}
