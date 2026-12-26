//! The recovery copies of what is open beside the drawing: a stencil open for editing has a copy of its own, and the changes of a master window are in the copy of what its master belongs to.
//!
//! Every window here has a store in a folder of its own and a profile in memory, and the interval passes when the test says so (`recovery_start.rs`). A crash is a window that goes with no close.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use diacraft_ui_egui::prefs_host::{LocaleSource, Profile, WindowPrefs};
use diacraft_ui_egui::{DiacraftApp, SavePicker, SaveRequest, start_session};
use egui::ViewportCommand;
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::files::recovery_start::{card_open, close_the_window, copies, copies_on_disk, leave_a_copy, let_the_interval_pass, shapes_on_view, start};
use crate::files::stencil_close::{Asked, stencil_unsaved, unsaved_stencil};
use crate::support::{Rest, TempDir, Window, call, commands, controlled_with, press, run_command, window};

/// How many copies the store takes.
const MOST_COPIES: usize = 32;

/// Whether the Recover drawings card is open with one row, a copy of the kind `kind` called `title`. The window state says the kind and names no copy, as a title is the name of a file.
#[track_caller]
fn assert_offered(w: &Window, kind: &str, title: &str) {
    assert_eq!(rows(w), json!([{"kind": kind, "closed": null}]));
    assert!(card_open(w) && w.query_all_by_label(title).next().is_some(), "the card has no row called {title}");
}

/// The person closes the program and answers Don't Save to every question, and the program ends.
fn let_everything_go(w: &mut Window) {
    close_the_window(w);
    w.rest();
    while w.state().element("prompt.dont_save").is_some() {
        press(w, "prompt.dont_save");
        w.rest();
    }
    eframe::App::on_exit(w.state_mut());
}

/// The rows of the Recover drawings card, as the window state says them.
fn rows(w: &Window) -> Value {
    w.state().window_state()["recovery"]["rows"].clone()
}

/// The masters of the stencil `id` as `stencil.list` lists them.
fn listed_masters(w: &mut Window, id: &str) -> Vec<Value> {
    let listed = w.state_mut().execute("stencil.list", &json!({})).unwrap();
    let stencils = listed["stencils"].as_array().unwrap();
    let stencil = stencils.iter().find(|stencil| stencil["id"] == id).unwrap_or_else(|| panic!("no stencil {id} in {listed}"));
    stencil["masters"].as_array().unwrap().clone()
}

/// The names of the masters of the stencil `id`.
fn masters(w: &mut Window, id: &str) -> Vec<String> {
    listed_masters(w, id).iter().map(|master| master["name"].as_str().unwrap().to_owned()).collect()
}

/// The names of the drawing's own masters.
fn drawing_masters(w: &Window) -> Vec<String> {
    w.state().session().drawing_document().unwrap().masters.iter().map(|master| master.name.as_deref().unwrap_or_default().to_owned()).collect()
}

/// The stencils that are open for editing: the id, the title and whether it has a file.
fn editable(w: &Window) -> Vec<(String, String, bool)> {
    w.state().session().editable_stencils().map(|stencil| (stencil.id.to_owned(), stencil.title.to_owned(), stencil.file.is_some())).collect()
}

/// Opens the last master of the stencil `id`, or of the drawing, in a window and drops a shape in it. → the window's id.
fn change_in_a_window(w: &mut Window, stencil: Option<&str>) -> String {
    let of = match stencil {
        Some(id) => json!({"stencil": id, "master": listed_masters(w, id).last().unwrap()["name"]}),
        None => json!({"master": drawing_masters(w).last().unwrap()}),
    };
    run_command(w, "master.edit", of);
    let id = w.state().session().master_windows().find(|window| window.in_front).unwrap().id;
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 0.5, "y": 0.5}));
    assert!(w.state().session().is_dirty(), "the master window has changes");
    id
}

/// A drawing saved under `own` with one rectangle, so that it is clean and has the master "Rectangle".
fn a_saved_drawing(root: &Path, own: &Path) -> Window {
    let mut w = start(root);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}));
    run_command(&mut w, "file.save_as", json!({"path": own.join("plan.diacraft")}));
    assert!(!w.state().session().drawing_is_dirty());
    w
}

/// Leaves one copy of a stencil in `root` the way a crash does. → the stencil's masters.
fn leave_a_stencil(root: &Path) -> Vec<String> {
    let mut w = start(root);
    let id = unsaved_stencil(&mut w);
    let_the_interval_pass(&mut w);
    assert_eq!(copies_on_disk(root), 1, "the stencil has a copy, and the drawing that nobody touched has none");
    masters(&mut w, &id)
}

/// The folder of every copy in the store at `root`.
fn folders(root: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(root).unwrap().flatten().map(|entry| entry.path()).filter(|path| path.is_dir()).collect()
}

/// Changes the details of the only copy in the store at `root`.
fn change_details(root: &Path, change: impl FnOnce(&mut Value)) {
    let file = folders(root)[0].join("drawing.json");
    let mut details: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    change(&mut details);
    std::fs::write(&file, serde_json::to_vec(&details).unwrap()).unwrap();
}

/// Other windows that hold `count` copies in the store at `root`, as long as the answer lives.
fn copies_of_others(root: &Path, count: usize) -> Vec<File> {
    let one = |n: usize| {
        let folder = root.join(format!("recovery-1-1-{n}"));
        std::fs::create_dir_all(&folder).unwrap();
        let lock = File::create(folder.join("live.lock")).unwrap();
        lock.lock().unwrap();
        std::fs::write(folder.join("drawing.diacraft"), b"copy").unwrap();
        std::fs::write(folder.join("drawing.json"), br#"{"title":"Other","original":null,"saved":"2026-12-12T00:00:00Z"}"#).unwrap();
        std::fs::write(folder.join("active"), b"0").unwrap();
        lock
    };
    (0..count).map(one).collect()
}

/// A stencil with a new master, and a crash: the next start lists it as a stencil, and Open gives it back with the master, open for editing, unsaved and with no file. Catches a stencil whose
/// changes are nowhere, and one that comes back as a drawing.
#[test]
fn a_changed_stencil_is_offered_after_a_crash() {
    let root = TempDir::new("recovery-stencil");
    let had = leave_a_stencil(root.path());
    let mut w = start(root.path());
    assert_offered(&w, "stencil", "Stencil1");
    assert!(card_open(&w) && w.query_by_label_contains("Stencil — ").is_some(), "the row says that it is a stencil");
    press(&mut w, "recovery.open.0");
    w.rest();
    assert_eq!(w.state().notice(), Some("Recovered stencil. Use Save As to give it a file."));
    let open = editable(&w);
    assert_eq!(open.iter().map(|(_, title, file)| (title.as_str(), *file)).collect::<Vec<_>>(), [("Stencil1", false)]);
    assert!(stencil_unsaved(&mut w, &open[0].0));
    assert_eq!(masters(&mut w, &open[0].0), had);
    assert!(!card_open(&w) && copies(&w) == 0, "the copy that is open is listed no more");
    assert!(!w.state().session().drawing_is_dirty() && shapes_on_view(&w) == 0, "the drawing of the start is as it was");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A recovered stencil that crashes again is offered again, once, whether or not it was changed in between.
#[test]
fn a_recovered_stencil_is_offered_again_after_another_crash() {
    let root = TempDir::new("recovery-stencil-twice");
    leave_a_stencil(root.path());
    for change in [false, true] {
        let mut w = start(root.path());
        press(&mut w, "recovery.open.0");
        w.rest();
        let id = editable(&w)[0].0.clone();
        if change {
            run_command(&mut w, "master.new", json!({"stencil": id}));
        }
        let_the_interval_pass(&mut w);
        assert_eq!(copies_on_disk(root.path()), 1, "one copy holds it");
    }
    let mut w = start(root.path());
    assert_offered(&w, "stencil", "Stencil1");
    press(&mut w, "recovery.open.0");
    w.rest();
    let id = editable(&w)[0].0.clone();
    assert_eq!(masters(&mut w, &id).len(), 2);
}

/// `app.quit` asks nothing, so nobody said to throw the stencil away: its copy stays, beside a clean drawing that has none.
#[test]
fn a_program_that_quits_leaves_the_copies() {
    let root = TempDir::new("recovery-stencil-quit");
    let (mut w, control) = controlled_with(|app| app.with_recovery(root.path().to_path_buf()));
    run_command(&mut w, "file.new", json!({}));
    unsaved_stencil(&mut w);
    let_the_interval_pass(&mut w);
    call(&mut w, &control, "app.quit", json!({})).expect("app.quit answers");
    w.advance(Duration::from_secs(1));
    w.step();
    assert!(commands(&w).contains(&ViewportCommand::Close), "the window closes and asks nothing");
    eframe::App::on_exit(w.state_mut());
    drop(w);
    let again = start(root.path());
    assert_offered(&again, "stencil", "Stencil1");
}

/// The changes of a master window of a clean drawing are in the drawing's copy, in a master of its own at the end: the master they were made of is as it was. Catches changes that are in no copy,
/// and a copy that puts them where nobody asked for them.
#[test]
fn a_changed_master_window_is_in_the_drawings_copy() {
    let (root, own) = (TempDir::new("recovery-window"), TempDir::new("recovery-window-drawing"));
    let mut w = a_saved_drawing(root.path(), own.path());
    change_in_a_window(&mut w, None);
    let_the_interval_pass(&mut w);
    assert_eq!(drawing_masters(&w), ["Rectangle"], "the drawing of the window has no new master");
    drop(w);
    let mut again = start(root.path());
    assert_offered(&again, "drawing", "plan.diacraft");
    press(&mut again, "recovery.open.0");
    again.rest();
    let words = "Recovered drawing. The changes of 1 master window are in the Document Stencil, as Rectangle (recovered).";
    assert_eq!(again.state().notice(), Some(words));
    assert_eq!(drawing_masters(&again), ["Rectangle", "Rectangle (recovered)"]);
    let doc = again.state().session().drawing_document().unwrap().clone();
    let shapes: Vec<usize> = doc.masters.iter().map(|master| master.shapes.walk().count()).collect();
    assert!(shapes[1] > shapes[0], "the new master holds the shape that was dropped in the window: {shapes:?}");
}

/// A stencil's master window is in the stencil's copy, and the drawing, which has no changes, has none.
#[test]
fn a_stencils_master_window_is_in_the_stencils_copy() {
    let (root, own) = (TempDir::new("recovery-stencil-window"), TempDir::new("recovery-stencil-window-files"));
    let mut w = start(root.path());
    let id = unsaved_stencil(&mut w);
    let name = masters(&mut w, &id)[0].clone();
    run_command(&mut w, "stencil.save_as", json!({"stencil": id, "path": own.file("Parts.diacraft-stencil")}));
    change_in_a_window(&mut w, Some(&id));
    assert!(!stencil_unsaved(&mut w, &id), "only the window has changes");
    let_the_interval_pass(&mut w);
    drop(w);
    let mut again = start(root.path());
    assert_offered(&again, "stencil", "Parts");
    press(&mut again, "recovery.open.0");
    again.rest();
    let id = editable(&again)[0].0.clone();
    assert_eq!(masters(&mut again, &id), [name.clone(), format!("{name} (recovered)")]);
}

/// Each copy goes with its own: a stencil that is saved, one that is closed with `discard`, and the drawing that is saved each take one away. Update puts a window's changes into the drawing, whose
/// next copy has them in the master and no second one.
#[test]
fn a_copy_goes_when_its_own_thing_is_saved_and_the_others_stay() {
    let (root, own) = (TempDir::new("recovery-each"), TempDir::new("recovery-each-files"));
    let mut w = a_saved_drawing(root.path(), own.path());
    let (saved, dropped) = (unsaved_stencil(&mut w), unsaved_stencil(&mut w));
    let window = change_in_a_window(&mut w, None);
    let_the_interval_pass(&mut w);
    assert_eq!(copies_on_disk(root.path()), 3);
    run_command(&mut w, "stencil.save_as", json!({"stencil": saved, "path": own.file("Parts.diacraft-stencil")}));
    assert_eq!(copies_on_disk(root.path()), 2, "the stencil that was saved");
    run_command(&mut w, "stencil.close", json!({"id": dropped, "discard": true}));
    assert_eq!(copies_on_disk(root.path()), 1, "the stencil that was closed");
    run_command(&mut w, "master.close", json!({"document": window, "update": true}));
    let_the_interval_pass(&mut w);
    assert_eq!(copies_on_disk(root.path()), 1, "the drawing has the window's changes now, and no file has them");
    run_command(&mut w, "file.save", json!({}));
    assert_eq!(copies_on_disk(root.path()), 0, "the drawing that was saved");
}

/// What Update put into the master is there after a crash, with no recovered master beside it.
#[test]
fn after_update_the_copy_holds_the_change_in_the_master() {
    let (root, own) = (TempDir::new("recovery-update"), TempDir::new("recovery-update-files"));
    let mut w = a_saved_drawing(root.path(), own.path());
    let window = change_in_a_window(&mut w, None);
    let_the_interval_pass(&mut w);
    run_command(&mut w, "master.close", json!({"document": window, "update": true}));
    let_the_interval_pass(&mut w);
    drop(w);
    let mut again = start(root.path());
    press(&mut again, "recovery.open.0");
    again.rest();
    assert_eq!(again.state().notice(), Some("Recovered drawing. Use Save As to give it a file."));
    assert_eq!(drawing_masters(&again), ["Rectangle"]);
}

/// Don't Save to each question of a close takes every copy away, as the person said so of each.
#[test]
fn dont_save_to_each_question_of_a_close_takes_every_copy_away() {
    let (root, own) = (TempDir::new("recovery-dont-save"), TempDir::new("recovery-dont-save-files"));
    let mut w = a_saved_drawing(root.path(), own.path());
    unsaved_stencil(&mut w);
    change_in_a_window(&mut w, None);
    let_the_interval_pass(&mut w);
    assert_eq!(copies_on_disk(root.path()), 2);
    let_everything_go(&mut w);
    assert_eq!(copies_on_disk(root.path()), 0);
}

/// Don't Save to a changed drawing and to a stencil that is open in it: the list has the drawing's last version and nothing of the stencil. Catches a stencil that is filed as closed, and one whose
/// copy is offered as that of a crash though the person let it go.
#[test]
fn a_stencil_that_is_closed_without_saving_keeps_no_version() {
    let root = TempDir::new("recovery-stencil-not-kept");
    let mut w = start(root.path());
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}));
    unsaved_stencil(&mut w);
    let_the_interval_pass(&mut w);
    assert_eq!(copies_on_disk(root.path()), 2, "the drawing and the stencil each have a copy");
    let_everything_go(&mut w);
    assert_eq!(copies_on_disk(root.path()), 1);
    drop(w);
    let again = start(root.path());
    let left = rows(&again);
    assert_eq!((left.as_array().map(Vec::len), &left[0]["kind"]), (Some(1), &json!("drawing")));
    assert!(left[0]["closed"].is_string(), "it is the version of a drawing that was closed: {left}");
}

/// The last version of a drawing holds the changes of its master window as a copy of a crash does, in a master of their own, and says so when it is opened.
#[test]
fn the_last_version_of_a_drawing_holds_the_changes_of_its_master_window() {
    let (root, own) = (TempDir::new("recovery-window-kept"), TempDir::new("recovery-window-kept-drawing"));
    let mut w = a_saved_drawing(root.path(), own.path());
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0}));
    change_in_a_window(&mut w, None);
    let_everything_go(&mut w);
    drop(w);
    let mut again = start(root.path());
    assert!(rows(&again)[0]["closed"].is_string());
    run_command(&mut again, "window.recover", json!({}));
    again.rest();
    press(&mut again, "recovery.open.0");
    again.rest();
    let words = "Recovered drawing. The changes of 1 master window are in the Document Stencil, as Rectangle (recovered).";
    assert_eq!(again.state().notice(), Some(words));
    assert_eq!((drawing_masters(&again), shapes_on_view(&again)), (vec!["Rectangle".to_owned(), "Rectangle (recovered)".to_owned()], 2));
}

/// The drawing was saved, and one of its master windows still has changes: the copy stays until the window is closed.
#[test]
fn the_drawings_copy_stays_while_its_master_window_has_changes() {
    let (root, own) = (TempDir::new("recovery-window-stays"), TempDir::new("recovery-window-stays-drawing"));
    let mut w = a_saved_drawing(root.path(), own.path());
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0}));
    let window = change_in_a_window(&mut w, None);
    let_the_interval_pass(&mut w);
    run_command(&mut w, "document.activate", json!({"document": "drawing"}));
    run_command(&mut w, "file.save", json!({}));
    assert!(!w.state().session().drawing_is_dirty());
    assert_eq!(copies_on_disk(root.path()), 1, "the window's changes are in no file");
    let_the_interval_pass(&mut w);
    assert_eq!(copies_on_disk(root.path()), 1);
    run_command(&mut w, "master.close", json!({"document": window, "update": false}));
    assert_eq!(copies_on_disk(root.path()), 0, "nothing is left to keep");
}

/// The details of a copy of 0.3.0 name no kind: it is a drawing's. A kind that this version does not know is listed with its title, refused in words and can be discarded. Catches a newer copy that
/// is taken for a drawing, and one whose row says that its details cannot be read.
#[test]
fn a_copy_of_0_3_0_without_a_kind_opens_as_a_drawing() {
    let root = TempDir::new("recovery-kind");
    leave_a_copy(root.path());
    change_details(root.path(), |details| {
        let details = details.as_object_mut().unwrap();
        assert_eq!(details.remove("kind"), Some(json!("drawing")), "the kind is always written");
        details.remove("masters");
    });
    let mut w = start(root.path());
    assert_offered(&w, "drawing", "Drawing1");
    press(&mut w, "recovery.open.0");
    w.rest();
    assert_eq!((w.state().notice(), shapes_on_view(&w)), (Some("Recovered drawing. Use Save As to give it a file."), 1));
}

#[test]
fn a_kind_this_version_does_not_know_is_listed_and_refused_in_words() {
    let root = TempDir::new("recovery-kind-unknown");
    leave_a_copy(root.path());
    change_details(root.path(), |details| details["kind"] = json!("x".repeat(300)));
    let mut w = start(root.path());
    assert_offered(&w, "unknown", "Drawing1");
    press(&mut w, "recovery.open.0");
    w.rest();
    assert!(w.query_by_label("This copy was made by a newer DiaCraft. Open it there.").is_some(), "the card says why");
    assert_eq!((copies(&w), shapes_on_view(&w)), (1, 0), "the copy stays listed, and nothing was opened");
    press(&mut w, "recovery.discard.0");
    w.rest();
    assert_eq!((copies(&w), copies_on_disk(root.path())), (0, 0));
}

/// The store takes one more copy, and a stencil has it when the drawing is changed: the stencil's copy gives way, the drawing's is written, and the status bar names the stencil once.
#[test]
fn with_no_room_the_drawings_copy_is_written_and_the_stencils_is_named() {
    let root = TempDir::new("recovery-no-room");
    let mut w = start(root.path());
    let others = copies_of_others(root.path(), MOST_COPIES - 1);
    unsaved_stencil(&mut w);
    let_the_interval_pass(&mut w);
    assert_eq!(copies_on_disk(root.path()), MOST_COPIES, "the stencil has the last place");
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}));
    let_the_interval_pass(&mut w);
    let words = "The copies of the drawings that are open need more room than the recovery store gives. Save Stencil1 to keep its changes.";
    assert_eq!(w.state().notice(), Some(words));
    w.advance(Duration::from_secs(2));
    w.rest();
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0}));
    assert_ne!(w.state().notice(), Some(words), "the command took the notice away");
    let_the_interval_pass(&mut w);
    assert_ne!(w.state().notice(), Some(words), "it is said once");
    drop(w);
    drop(others);
    let again = start(root.path());
    let offered = rows(&again);
    let count = |kind: &str| offered.as_array().unwrap().iter().filter(|row| row["kind"] == kind).count();
    assert_eq!((count("drawing"), count("stencil")), (MOST_COPIES, 0), "the drawing's copy is there beside the {} of others", MOST_COPIES - 1);
}

/// Opening a stencil's copy asks for no clean drawing: the drawing that is open keeps its changes and stays unsaved, and no drawing comes beside it. A stencil that is open stays too.
#[test]
fn opening_a_stencils_copy_leaves_the_drawing_and_its_changes() {
    let root = TempDir::new("recovery-stencil-beside");
    leave_a_stencil(root.path());
    let mut w = start(root.path());
    press(&mut w, "recovery.later");
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}));
    let before = unsaved_stencil(&mut w);
    let drawings = w.state().window_state()["drawings"].clone();
    run_command(&mut w, "window.recover", json!({}));
    press(&mut w, "recovery.open.0");
    w.rest();
    assert_eq!((shapes_on_view(&w), w.state().session().drawing_is_dirty()), (1, true));
    assert_eq!(w.state().window_state()["drawings"], drawings, "the same drawings are open");
    let open = editable(&w);
    assert_eq!(open.len(), 2, "{open:?}");
    assert!(open.iter().any(|(id, ..)| *id == before) && open[0].0 != open[1].0);
}

/// With no drawing open, a new blank one is made for the stencil to stand beside.
#[test]
fn a_stencils_copy_opens_with_no_drawing_open() {
    let root = TempDir::new("recovery-stencil-alone");
    leave_a_stencil(root.path());
    let mut w = start(root.path());
    press(&mut w, "recovery.later");
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    press(&mut w, "backstage.Close");
    w.rest();
    assert!(w.state().session().document().is_none(), "no drawing is open");
    run_command(&mut w, "window.recover", json!({}));
    press(&mut w, "recovery.open.0");
    w.rest();
    assert_eq!((shapes_on_view(&w), editable(&w).len()), (0, 1));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A stencil that had a file has none when it comes back, so nothing is written over the file: the Save dialog starts at its place and its name, after a second crash too.
#[test]
fn save_as_of_a_recovered_stencil_starts_where_it_stood() {
    let (root, own) = (TempDir::new("recovery-place"), TempDir::new("recovery-place-files"));
    let file = own.file("Parts.vssx");
    let mut w = start(root.path());
    let id = unsaved_stencil(&mut w);
    run_command(&mut w, "stencil.save_as", json!({"stencil": id, "path": file}));
    run_command(&mut w, "master.new", json!({"stencil": id}));
    let_the_interval_pass(&mut w);
    drop(w);
    let kept = std::fs::read(&file).unwrap();
    let mut second = start(root.path());
    press(&mut second, "recovery.open.0");
    second.rest();
    let id = editable(&second)[0].0.clone();
    run_command(&mut second, "master.new", json!({"stencil": id}));
    let_the_interval_pass(&mut second);
    drop(second);

    let asked = Asked::default();
    let requests = Arc::clone(&asked);
    let picker: SavePicker = Arc::new(move |request: SaveRequest| {
        requests.lock().unwrap().push(request);
        None
    });
    let prefs = Profile::<WindowPrefs>::in_memory(LocaleSource::Fixed(None));
    let app = DiacraftApp::new(start_session(), None).with_prefs(prefs).with_save_picker(picker).with_recovery(root.path().to_path_buf());
    let mut w = window(app, [900.0, 600.0]);
    w.rest();
    press(&mut w, "recovery.open.0");
    w.rest();
    assert_eq!(editable(&w).iter().map(|(_, title, file)| (title.as_str(), *file)).collect::<Vec<_>>(), [("Parts", false)]);
    close_the_window(&mut w);
    w.rest();
    press(&mut w, "prompt.save");
    w.rest();
    let asked = asked.lock().unwrap();
    // The place kept is the file's real one: on a Mac the system's folder for temporary files is a link.
    let place = own.path().canonicalize().unwrap();
    assert_eq!(
        asked.iter().map(|request| (request.name.as_str(), request.directory.as_deref())).collect::<Vec<_>>(),
        [("Parts.vssx", Some(place.as_path()))]
    );
    assert_eq!(std::fs::read(&file).unwrap(), kept, "the file is as it was");
}
