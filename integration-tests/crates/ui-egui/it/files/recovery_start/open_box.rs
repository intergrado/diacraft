//! The words of a text box that is still open are in the recovery copy: a copy that is due holds the drawing as leaving the box would leave it, and the box stays as it was.

use std::collections::BTreeMap;
use std::path::Path;

use diacraft_engine::Session;
use diacraft_ui_egui::edit::plain_text;
use diacraft_ui_egui::prefs_host::{LocaleSource, Profile, WindowPrefs};
use diacraft_ui_egui::{DiacraftApp, Stage, start_session};
use egui::{Key, Modifiers, ViewportCommand};
use serde_json::json;

use super::{INTERVAL, close_the_window, copies, let_the_interval_pass, shapes_on_view, start};
use crate::drawings::strip::beside;
use crate::edit::text::editing::{click_at, key, shape_ids, type_text};
use crate::edit::text::table_cells::{drawing, table_of};
use crate::files::saving::ctrl;
use crate::support::{Rest, TempDir, Window, call, commands, controlled_with, run_command};

/// The drawing of each copy in the store at `root`, read as a start reads it, in the order of their folders. A slot keeps two copies, and its marker names the one that stands.
fn copies_read(root: &Path) -> Vec<Session> {
    let mut folders: Vec<_> = std::fs::read_dir(root).unwrap().flatten().filter(|entry| entry.path().is_dir()).map(|entry| entry.path()).collect();
    folders.sort();
    folders
        .iter()
        .filter_map(|folder| {
            let drawing = match std::fs::read(folder.join("active")).ok()?.first()? {
                b'0' => folder.join("drawing.diacraft"),
                _ => folder.join("drawing-next.diacraft"),
            };
            let mut session = Session::new();
            session.accept_recovery(diacraft_engine::recovery::read(&drawing).unwrap()).unwrap();
            Some(session)
        })
        .collect()
}

/// The words of each shape of the first page of `session`.
fn words(session: &Session) -> Vec<String> {
    let doc = session.document().unwrap();
    let page = doc.pages.get(0).unwrap();
    page.shapes.iter().map(|shape| plain_text(doc, page.id, shape.id)).collect()
}

/// The words of the shapes of each copy in the store at `root`.
fn copy_words(root: &Path) -> Vec<Vec<String>> {
    copies_read(root).iter().map(words).collect()
}

/// The files of the copies at `root` and their bytes: any write of a copy changes them, as it goes to the other of the two.
fn store_files(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    for folder in std::fs::read_dir(root).unwrap().flatten().filter(|entry| entry.path().is_dir()) {
        for file in std::fs::read_dir(folder.path()).unwrap().flatten() {
            let name = format!("{}/{}", folder.file_name().to_string_lossy(), file.file_name().to_string_lossy());
            files.insert(name, std::fs::read(file.path()).unwrap_or_default());
        }
    }
    files
}

/// The words of shape `id` on the first page of the drawing in front.
fn words_of(w: &Window, id: u32) -> String {
    let doc = w.state().session().document().unwrap();
    plain_text(doc, doc.pages.get(0).unwrap().id, id)
}

/// Drops a rectangle at `x`, 2 inches on the page of the drawing in front. → its `ID`.
fn drop_box(w: &mut Window, x: f64) -> u32 {
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 2.0}));
    *shape_ids(w).last().unwrap()
}

/// A window whose drawing holds a rectangle with `word`, unsaved, and whose copy of that is written.
fn with_a_word(root: &Path, word: &str) -> (Window, u32) {
    let mut w = start(root);
    let id = drop_box(&mut w, 2.0);
    run_command(&mut w, "shape.set_text", json!({"id": id, "text": word}));
    let_the_interval_pass(&mut w);
    assert_eq!(copy_words(root), [[word.to_owned()]], "the copy before the box");
    (w, id)
}

/// Opens the box of the shape at (2, 2) inches and types `text` over what it holds, leaving it open.
fn type_over(w: &mut Window, text: &str) {
    click_at(w, 2.0, 2.0);
    key(w, Key::F2, Modifiers::NONE);
    type_text(w, text);
    assert_eq!(w.state().edited_text(), Some(text), "the box is open");
}

/// The case of the hand test: the interval passes while a box is open, and the copy holds the words, the box stays open as it was, and the drawing is not changed.
#[test]
fn a_copy_due_while_a_box_is_open_holds_the_typed_words() {
    let root = TempDir::new("box-copy");
    let (mut w, id) = with_a_word(root.path(), "one");
    type_over(&mut w, "two");
    let selection = w.state().edited_text_selection();
    let revision = w.state().session().revision();
    let steps = w.state().session().history().unwrap().undo_len();
    let dirty = w.state().is_dirty();
    let_the_interval_pass(&mut w);
    assert_eq!(copy_words(root.path()), [["two"]], "the copy holds the words of the open box");
    assert_eq!(w.state().edited_text(), Some("two"), "the box is still open");
    assert_eq!(w.state().edited_text_selection(), selection, "with the same cursor");
    assert_eq!(words_of(&w, id), "one", "the drawing is as it was");
    assert_eq!(w.state().session().revision(), revision);
    assert_eq!(w.state().session().history().unwrap().undo_len(), steps, "no undo step");
    assert_eq!(w.state().is_dirty(), dirty);
}

/// The box keeps its own Undo after a copy, and words taken back before the box is left are not in the next copy.
#[test]
fn the_box_keeps_its_own_undo_after_a_copy() {
    let root = TempDir::new("box-undo");
    let (mut w, id) = with_a_word(root.path(), "one");
    type_over(&mut w, "two");
    let_the_interval_pass(&mut w);
    assert_eq!(copy_words(root.path()), [["two"]]);
    key(&mut w, Key::Z, ctrl());
    assert_eq!(w.state().edited_text(), Some("one"), "the box's own Undo");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(words_of(&w, id), "one");
    let_the_interval_pass(&mut w);
    assert_eq!(copy_words(root.path()), [["one"]], "the next copy holds what the drawing has");
}

/// Escape keeps the words: the drawing has them and so does the next copy. An Undo of the drawing takes them back, and the copy follows.
#[test]
fn escape_keeps_the_words_in_the_drawing_and_in_the_next_copy() {
    let root = TempDir::new("box-escape");
    let (mut w, id) = with_a_word(root.path(), "one");
    type_over(&mut w, "two");
    let_the_interval_pass(&mut w);
    assert_eq!(copy_words(root.path()), [["two"]]);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(words_of(&w, id), "two");
    let_the_interval_pass(&mut w);
    assert_eq!(copy_words(root.path()), [["two"]]);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(words_of(&w, id), "one");
    let_the_interval_pass(&mut w);
    assert_eq!(copy_words(root.path()), [["one"]]);
}

/// A box that is open and unchanged is written once: nothing is written again while nothing is typed, and a box that has not been typed in writes nothing.
#[test]
fn a_box_that_is_open_and_unchanged_is_written_once() {
    let root = TempDir::new("box-once");
    let (mut w, _id) = with_a_word(root.path(), "one");
    click_at(&mut w, 2.0, 2.0);
    key(&mut w, Key::F2, Modifiers::NONE);
    let before = store_files(root.path());
    let_the_interval_pass(&mut w);
    assert_eq!(store_files(root.path()), before, "a box with nothing typed writes nothing");
    type_text(&mut w, "two");
    let_the_interval_pass(&mut w);
    assert_eq!(copy_words(root.path()), [["two"]]);
    let written = store_files(root.path());
    for _ in 0..3 {
        let_the_interval_pass(&mut w);
    }
    assert_eq!(store_files(root.path()), written, "no second copy while nothing is typed");
    type_text(&mut w, " and three");
    let_the_interval_pass(&mut w);
    assert_eq!(copy_words(root.path()), [["two and three"]], "typing again writes again");
}

/// With two drawings open, each copy holds its own drawing, and the one in front holds the words of its open box.
#[test]
fn each_of_two_drawings_keeps_its_own_words() {
    let root = TempDir::new("box-two-drawings");
    let (mut w, _id) = with_a_word(root.path(), "one");
    beside(&mut w);
    let other = drop_box(&mut w, 2.0);
    run_command(&mut w, "shape.set_text", json!({"id": other, "text": "behind"}));
    let_the_interval_pass(&mut w);
    type_over(&mut w, "two");
    let_the_interval_pass(&mut w);
    let mut all = copy_words(root.path());
    all.sort();
    assert_eq!(all, [["one"], ["two"]]);
}

/// The words typed in a cell of a table are in the copy.
#[test]
fn a_cell_of_a_table_is_kept() {
    let root = TempDir::new("box-cell");
    let dir = TempDir::new("box-cell-file");
    let path = dir.file("table.fodg");
    std::fs::write(&path, drawing()).unwrap();
    let mut w = start(root.path());
    run_command(&mut w, "file.open", json!({"path": path}));
    let (_table, cells) = table_of(&w);
    run_command(&mut w, "window.editText", json!({"id": cells[0]}));
    type_text(&mut w, "typed in a cell");
    let_the_interval_pass(&mut w);
    let copy = copies_read(root.path()).pop().expect("a copy of the drawing");
    let doc = copy.document().unwrap();
    assert!(plain_text(doc, doc.pages.get(0).unwrap().id, cells[0]).contains("typed in a cell"));
    assert_eq!(w.state().edited_text(), Some("typed in a cell"), "the box is still open");
}

/// The words typed on a connector are in the copy.
#[test]
fn a_connectors_label_is_kept() {
    let root = TempDir::new("box-connector");
    let mut w = start(root.path());
    let from = drop_box(&mut w, 2.0);
    let to = drop_box(&mut w, 6.0);
    run_command(&mut w, "connector.add", json!({"page": 1, "from": {"id": from}, "to": {"id": to}}));
    let link = *shape_ids(&w).last().unwrap();
    run_command(&mut w, "window.editText", json!({"id": link}));
    type_text(&mut w, "Yes");
    let_the_interval_pass(&mut w);
    let copy = copies_read(root.path()).pop().expect("a copy of the drawing");
    let doc = copy.document().unwrap();
    assert_eq!(plain_text(doc, doc.pages.get(0).unwrap().id, link), "Yes");
    assert_eq!(words_of(&w, link), "", "the drawing is as it was");
}

/// The words typed in the box of a master window are in the copy of the drawing, in the master the window's changes go into.
#[test]
fn a_master_windows_box_is_kept() {
    let root = TempDir::new("box-master");
    let own = TempDir::new("box-master-drawing");
    let mut w = start(root.path());
    drop_box(&mut w, 2.0);
    run_command(&mut w, "file.save_as", json!({"path": own.file("plan.diacraft")}));
    run_command(&mut w, "master.edit", json!({"master": "Rectangle"}));
    let in_window = *shape_ids(&w).first().unwrap();
    run_command(&mut w, "window.editText", json!({"id": in_window}));
    type_text(&mut w, "in the master");
    let_the_interval_pass(&mut w);
    let copy = copies_read(root.path()).pop().expect("a copy of the drawing");
    let doc = copy.drawing_document().unwrap();
    let said: Vec<String> =
        doc.masters.iter().flat_map(|master| master.shapes.walk().map(|(shape, _)| diacraft_ui_egui::edit::shape_text(shape))).collect();
    assert!(said.iter().any(|text| text == "in the master"), "{said:?}");
    assert_eq!(w.state().edited_text(), Some("in the master"), "the box is still open");
}

/// A new box that holds nothing makes no copy. One with words is in the copy, while the drawing has no shape yet.
#[test]
fn a_new_text_box_is_kept_once_it_holds_words() {
    let root = TempDir::new("box-new");
    let mut w = start(root.path());
    run_command(&mut w, "tool.text", json!({}));
    click_at(&mut w, 4.0, 4.0);
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "a new box is open");
    let_the_interval_pass(&mut w);
    assert!(copy_words(root.path()).is_empty(), "an empty box is no shape");
    type_text(&mut w, "A new note");
    let_the_interval_pass(&mut w);
    assert_eq!(copy_words(root.path()), [["A new note"]]);
    assert!(shape_ids(&w).is_empty(), "the drawing has no shape while the box is open");
}

/// A text box whose words are all taken out is kept as leaving it leaves it: the shape with no words.
#[test]
fn a_text_box_emptied_is_kept_empty() {
    let root = TempDir::new("box-emptied");
    let mut w = start(root.path());
    run_command(&mut w, "text.box", json!({"page": 1, "x": 2.0, "y": 2.0, "text": "one"}));
    let id = *shape_ids(&w).last().unwrap();
    let_the_interval_pass(&mut w);
    assert_eq!(copy_words(root.path()), [["one"]]);
    run_command(&mut w, "window.editText", json!({"id": id}));
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert_eq!(w.state().edited_text(), Some(""));
    let_the_interval_pass(&mut w);
    assert_eq!(copy_words(root.path()), [[""]]);
}

/// A program's quit ends the typing first, and then goes on as for any changed drawing: the words are in the drawing, and no copy of it is taken away.
#[test]
fn a_programs_quit_ends_the_typing_first() {
    let root = TempDir::new("box-quit");
    let own = TempDir::new("box-quit-drawing");
    let prefs = Profile::<WindowPrefs>::in_memory(LocaleSource::Fixed(None));
    let dir = root.path().to_path_buf();
    let (mut w, control) = controlled_with(|app| app.with_prefs(prefs).with_recovery(dir));
    run_command(&mut w, "file.new", json!({}));
    let id = drop_box(&mut w, 2.0);
    run_command(&mut w, "file.save_as", json!({"path": own.file("plan.diacraft")}));
    type_over(&mut w, "two");
    let_the_interval_pass(&mut w);
    call(&mut w, &control, "app.quit", json!({})).expect("app.quit answers");
    w.advance(std::time::Duration::from_secs(1));
    w.step();
    assert!(commands(&w).contains(&ViewportCommand::Close), "the window closes and asks nothing");
    close_the_window(&mut w);
    assert_eq!(words_of(&w, id), "two", "the typing was ended first");
    assert!(w.state().edited_text().is_none());
    eframe::App::on_exit(w.state_mut());
    drop(w);
    assert_eq!(copy_words(root.path()), [["two"]], "the copy stays");
}

/// A window that ends without any question, as at the end of a session, takes no copy away whose words are only in a box.
#[test]
fn an_end_without_a_question_takes_no_copy_of_typed_words_away() {
    let root = TempDir::new("box-exit");
    let own = TempDir::new("box-exit-drawing");
    let mut w = start(root.path());
    drop_box(&mut w, 2.0);
    run_command(&mut w, "file.save_as", json!({"path": own.file("plan.diacraft")}));
    type_over(&mut w, "two");
    let_the_interval_pass(&mut w);
    assert_eq!(copy_words(root.path()), [["two"]]);
    eframe::App::on_exit(w.state_mut());
    drop(w);
    let again = start(root.path());
    assert_eq!(copies(&again), 1, "the copy stays and is offered");
    assert_eq!(copy_words(root.path()), [["two"]]);
    assert_eq!(shapes_on_view(&again), 0, "the start is the new blank drawing");
}

/// The window's Close button sends the box and asks about the drawing it changed: nothing is lost by it.
#[test]
fn the_close_button_sends_the_box_and_asks() {
    let root = TempDir::new("box-close");
    let own = TempDir::new("box-close-drawing");
    let mut w = start(root.path());
    let id = drop_box(&mut w, 2.0);
    run_command(&mut w, "file.save_as", json!({"path": own.file("plan.diacraft")}));
    type_over(&mut w, "two");
    close_the_window(&mut w);
    w.rest();
    assert_eq!(words_of(&w, id), "two");
    assert!(w.state().element("prompt.dont_save").is_some(), "the question about the changes");
}

/// A panic that is caught and shown ends nothing: the box stays open, and the copy still holds its words.
#[test]
fn a_panic_that_is_caught_leaves_the_box_and_its_copy() {
    let root = TempDir::new("box-panic");
    let fail = std::rc::Rc::new(std::cell::Cell::new(false));
    let prefs = Profile::<WindowPrefs>::in_memory(LocaleSource::Fixed(None));
    let dir = root.path().to_path_buf();
    let probe_fails = std::rc::Rc::clone(&fail);
    let app = DiacraftApp::new(start_session(), None).with_prefs(prefs).with_recovery(dir).with_probe(move |stage| {
        if matches!(stage, Stage::Frame) && probe_fails.replace(false) {
            panic!("a probe panics");
        }
    });
    let mut w = crate::support::window(app, [900.0, 600.0]);
    w.rest();
    let id = drop_box(&mut w, 2.0);
    run_command(&mut w, "shape.set_text", json!({"id": id, "text": "one"}));
    type_over(&mut w, "two");
    fail.set(true);
    w.step();
    w.rest();
    assert_eq!(w.state().ui_panics(), 1, "the panic was caught");
    assert_eq!(w.state().edited_text(), Some("two"), "the box is still open");
    w.advance(std::time::Duration::from_secs(INTERVAL * 60));
    w.rest();
    assert_eq!(copy_words(root.path()), [["two"]]);
}
