//! A stencil file a person chooses is read beside the window's thread: the window goes on while it is read, the title list has a row that says Reading..., and the window takes the model
//! without reading the file again. The reads are held by the test and run on the test's thread when it lets them go, so that nothing here waits on another thread's time.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use diacraft_engine::Session;
use diacraft_engine::stencil::models_parsed;
use diacraft_ui_egui::{FilePicker, work};
use egui::{Event, Key, Modifiers, PointerButton};
use serde_json::json;

use super::{WIDE, hit, many_masters, open_from_the_flyout, opened_ids, picker, rows, write_stencil};
use crate::edit::text::editing::{drag_tile_to, edit_window_with, key_without_waiting, shape_ids};
use crate::files::saving::ctrl;
use crate::support::{Rest, TempDir, Window, elements_named, run_command};

const CHILD: &str = "DIACRAFT_UI_STENCIL_READ_CHILD";

/// The reads the window asks for, held until the test lets them go.
#[derive(Clone, Default)]
pub(crate) struct HeldReads(Arc<Mutex<Vec<HeldRead>>>);

/// A read the window asked for, not yet run.
type HeldRead = Box<dyn FnOnce() + Send>;

impl HeldReads {
    /// What the window is given to run its reads with: it keeps each one.
    pub(crate) fn runner(&self) -> impl Fn(HeldRead) + Send + Sync + 'static {
        let held = self.clone();
        move |read| held.0.lock().unwrap().push(read)
    }

    pub(crate) fn len(&self) -> usize {
        self.0.lock().unwrap().len()
    }

    /// Runs the reads that are held, on this thread, in the order they were asked for. → how many there were.
    pub(crate) fn let_go(&self) -> usize {
        let reads = std::mem::take(&mut *self.0.lock().unwrap());
        let count = reads.len();
        reads.into_iter().for_each(|read| read());
        count
    }
}

/// Whether this is the process of its own the test `name` runs in; where it is not, runs it in one and fails if it fails. The count of parsed stencils and the memory a read reserves are
/// totals of the process, which the other tests of this binary would move.
fn alone(name: &str) -> bool {
    if std::env::var(CHILD).is_ok_and(|child| child == name) {
        return true;
    }
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &format!("stencils::stencil_files::reading::{name}"), "--nocapture", "--test-threads=1"])
        .env(CHILD, name)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && stdout.contains("1 passed"), "the child failed:\n{stdout}\n{}", String::from_utf8_lossy(&out.stderr));
    false
}

/// A dialog that chooses each of `files` in turn.
fn choosing(files: &[PathBuf]) -> FilePicker {
    let picks = Arc::new(Mutex::new(files.iter().rev().cloned().collect::<Vec<_>>()));
    Arc::new(move || picks.lock().unwrap().pop())
}

/// A window whose reads are held, with a dialog that chooses each of `files` in turn.
fn window_holding(files: &[PathBuf]) -> (Window, HeldReads) {
    let held = HeldReads::default();
    let (chooser, runner) = (choosing(files), held.runner());
    let w = edit_window_with(WIDE, |app| app.with_stencil_picker(chooser).with_stencil_reads_run_by(runner));
    (w, held)
}

/// The names of the files whose rows say Reading..., from the top.
fn reading(w: &Window) -> Vec<String> {
    let mut found = elements_named(w, "shapes.reading.");
    found.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y));
    found.into_iter().map(|(name, ..)| name.trim_start_matches("shapes.reading.").to_owned()).collect()
}

/// Chooses Close on the right-click menu of the row of the file `name` that is being read.
fn close_the_row(w: &mut Window, name: &str) {
    let at = w.state().element(&format!("shapes.reading.{name}")).expect("the row is drawn").rect.center();
    for _ in 0..3 {
        crate::support::move_to(w, at);
    }
    for pressed in [true, false] {
        crate::support::input(w, Event::PointerButton { pos: at, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
    }
    w.step();
    w.step();
    hit(w, "shapes.titleMenu.close");
}

/// A drawing on the disk that names no built-in stencil.
fn write_drawing(dir: &TempDir) -> PathBuf {
    let drawing = dir.file("plan.vsdx");
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("stencil.close", &json!({"id": "basic"})).unwrap();
    s.execute("file.save_as", &json!({"path": drawing.to_str().unwrap()})).unwrap();
    drawing
}

fn masters_of(w: &Window) -> usize {
    w.state().session().stencils().iter().map(|stencil| stencil.master_count()).sum()
}

#[test]
fn the_window_goes_on_while_a_stencil_is_read() {
    if !alone("the_window_goes_on_while_a_stencil_is_read") {
        return;
    }
    let dir = TempDir::new("read-beside");
    let (mut w, held) = window_holding(&[write_stencil(&dir, "Mine.vssx")]);
    let parsed = models_parsed();
    work::reset();
    open_from_the_flyout(&mut w);
    assert!(opened_ids(&w).is_empty(), "the stencil is not open while its file is read");
    assert_eq!((held.len(), models_parsed() - parsed), (1, 0), "one read is asked for, and the window's thread read nothing");
    assert_eq!(reading(&w), ["Mine.vssx"], "the title list has its row");
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    assert_eq!(shape_ids(&w).len(), 1, "the drawing goes on being edited");
    assert_eq!((reading(&w).len(), held.len()), (1, 1), "and the read still runs");
    held.let_go();
    assert_eq!(diacraft_engine::memory::reserved(), 0, "the read gave back the memory it reserved before the window takes the model");
    w.rest();
    assert_eq!(opened_ids(&w), ["file-1"]);
    assert_eq!(w.state().window_state()["stencil"], "file-1", "the stencil is the one shown");
    assert!(reading(&w).is_empty(), "the row that said Reading... is gone");
    assert!(rows(&mut w).contains(&"Mine".to_owned()), "and the stencil has its row");
    assert_eq!(w.state().tile_art(Some("file-1"), "1"), Some("icon"), "its first tile has its picture");
    assert_eq!((work::work().stencil_reads, models_parsed() - parsed), (1, 1), "the file was read once");
    assert_eq!(w.state().notice(), None);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn close_on_the_row_drops_the_read_and_another_file_can_be_read() {
    let dir = TempDir::new("read-closed");
    let (mine, other) = (write_stencil(&dir, "Mine.vssx"), write_stencil(&dir, "Other.vssx"));
    let (mut w, held) = window_holding(&[mine, other]);
    open_from_the_flyout(&mut w);
    close_the_row(&mut w, "Mine.vssx");
    assert!(reading(&w).is_empty(), "the row is gone");
    assert_eq!(held.let_go(), 1, "the thread of the closed read goes on to its end");
    w.rest();
    assert!(opened_ids(&w).is_empty(), "and what it brings back is not taken");
    assert_eq!(w.state().notice(), None);
    open_from_the_flyout(&mut w);
    assert_eq!(held.let_go(), 1);
    w.rest();
    assert_eq!(opened_ids(&w).len(), 1);
    assert_eq!(rows(&mut w).last().map(String::as_str), Some("Other"));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn two_files_chosen_one_after_the_other_are_read_one_at_a_time_in_that_order() {
    if !alone("two_files_chosen_one_after_the_other_are_read_one_at_a_time_in_that_order") {
        return;
    }
    let dir = TempDir::new("read-two");
    let (first, second) = (write_stencil(&dir, "First.vssx"), write_stencil(&dir, "Second.vssx"));
    let (mut w, held) = window_holding(&[first, second]);
    let parsed = models_parsed();
    open_from_the_flyout(&mut w);
    open_from_the_flyout(&mut w);
    assert_eq!(reading(&w), ["First.vssx", "Second.vssx"]);
    assert_eq!(held.len(), 1, "one file is read at a time");
    held.let_go();
    w.rest();
    assert_eq!(opened_ids(&w), ["file-1"]);
    assert_eq!((reading(&w), held.len()), (vec!["Second.vssx".to_owned()], 1), "then the next");
    held.let_go();
    w.rest();
    assert_eq!(opened_ids(&w), ["file-1", "file-2"]);
    assert!(reading(&w).is_empty());
    assert_eq!(w.state().window_state()["stencil"], "file-2");
    assert_eq!(models_parsed() - parsed, 2, "each file was parsed once, the second too, although the window had a stencil by then");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_file_that_is_no_stencil_is_refused_in_todays_notice() {
    let dir = TempDir::new("read-refused");
    let drawing = write_drawing(&dir);
    let (mut w, held) = window_holding(&[drawing]);
    open_from_the_flyout(&mut w);
    assert_eq!(reading(&w), ["plan.vsdx"]);
    assert_eq!(w.state().notice(), None, "nothing is said before the file is read");
    held.let_go();
    w.rest();
    assert!(reading(&w).is_empty() && opened_ids(&w).is_empty());
    let notice = w.state().notice().unwrap_or("no notice").to_owned();
    assert!(notice.starts_with("The stencil could not be opened: ") && notice.contains("not a stencil"), "{notice}");
    assert!(!notice.contains("read-refused"), "the folder is not in the words: {notice}");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_new_drawing_opened_while_a_stencil_is_read_takes_the_stencil() {
    if !alone("a_new_drawing_opened_while_a_stencil_is_read_takes_the_stencil") {
        return;
    }
    let dir = TempDir::new("read-then-open");
    let (mine, other, drawing) = (write_stencil(&dir, "Mine.vssx"), write_stencil(&dir, "Other.vssx"), write_drawing(&dir));
    let held = HeldReads::default();
    let (chooser, runner) = (choosing(&[mine, other]), held.runner());
    let mut w = edit_window_with(WIDE, |app| app.with_stencil_picker(chooser).with_file_picker(picker(drawing)).with_stencil_reads_run_by(runner));
    let parsed = models_parsed();
    open_from_the_flyout(&mut w);
    open_from_the_flyout(&mut w);
    // The drawing's read waits for the memory for as long as the test holds it, so it is still running when the stencil's ends.
    let taken = diacraft_engine::memory::reserve_read();
    key_without_waiting(&mut w, Key::F12, ctrl());
    let started = Instant::now();
    while w.state().opening_now().is_none() {
        assert!(started.elapsed() < Duration::from_secs(30), "the Open dialog did not answer");
        w.step();
        std::thread::sleep(Duration::from_millis(2));
    }
    held.let_go();
    for _ in 0..5 {
        w.step();
    }
    assert!(w.state().opening_now().is_some(), "the drawing is still being read");
    assert!(opened_ids(&w).is_empty(), "the stencil waits for the drawing that is being read");
    assert_eq!(held.len(), 0, "and the next file is not read while the drawing is");
    drop(taken);
    w.rest();
    assert_eq!(w.state().window_title(), "plan.vsdx - DiaCraft", "the drawing was not refused for the stencil's read");
    assert_eq!(opened_ids(&w), ["file-1"], "the stencil came into the new drawing");
    assert_eq!(held.let_go(), 1, "then the next file is read");
    w.rest();
    assert_eq!(opened_ids(&w), ["file-1", "file-2"]);
    assert_eq!(models_parsed() - parsed, 2, "each was parsed once");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_file_chosen_while_a_drawing_is_read_is_read_after_it() {
    if !alone("a_file_chosen_while_a_drawing_is_read_is_read_after_it") {
        return;
    }
    let dir = TempDir::new("chosen-during-open");
    let (mine, drawing) = (write_stencil(&dir, "Mine.vssx"), write_drawing(&dir));
    let held = HeldReads::default();
    // The stencil's dialog answers when the test lets it, after the drawing's read has begun.
    let (release, gate) = std::sync::mpsc::channel::<()>();
    let gate = Mutex::new(gate);
    let chooser: FilePicker = Arc::new(move || {
        gate.lock().ok()?.recv().ok()?;
        Some(mine.clone())
    });
    let runner = held.runner();
    let mut w = edit_window_with(WIDE, |app| app.with_stencil_picker(chooser).with_stencil_reads_run_by(runner));
    w.state_mut().execute("shapes.openStencil", &json!({})).unwrap();
    w.rest_holding();
    // The drawing's read waits for the memory for as long as the test holds it.
    let taken = diacraft_engine::memory::reserve_read();
    let ctx = w.ctx.clone();
    w.state_mut().open_path(&ctx, drawing);
    release.send(()).unwrap();
    let started = Instant::now();
    while w.state().stencil_dialog_open() {
        assert!(started.elapsed() < Duration::from_secs(30), "the stencil dialog did not answer");
        w.step();
        std::thread::sleep(Duration::from_millis(2));
    }
    for _ in 0..5 {
        w.step();
    }
    assert!(w.state().opening_now().is_some(), "the drawing is still being read");
    assert_eq!(reading(&w), ["Mine.vssx"], "the file waits with its row");
    assert_eq!(held.len(), 0, "and is not read while the drawing is");
    drop(taken);
    w.rest();
    assert_eq!(w.state().window_title(), "plan.vsdx - DiaCraft");
    // It was chosen for the drawing that is behind, and is read once that one is in front.
    run_command(&mut w, "window.showView", json!({"view": 1}));
    assert_eq!(held.let_go(), 1, "then it is read");
    w.rest();
    assert_eq!(opened_ids(&w), ["file-1"]);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_file_that_changed_after_it_was_read_is_read_again_by_the_window() {
    if !alone("a_file_that_changed_after_it_was_read_is_read_again_by_the_window") {
        return;
    }
    let dir = TempDir::new("read-changed");
    let mine = write_stencil(&dir, "Mine.vssx");
    let (mut w, held) = window_holding(std::slice::from_ref(&mine));
    let parsed = models_parsed();
    open_from_the_flyout(&mut w);
    held.let_go();
    std::fs::write(&mine, many_masters(7)).unwrap();
    w.rest();
    assert_eq!((opened_ids(&w).len(), masters_of(&w)), (1, 7), "the model of the file as it is");
    assert_eq!(models_parsed() - parsed, 2, "once beside and once by the window");
    assert_eq!(w.state().notice(), None);
}

#[test]
fn a_file_that_went_after_it_was_read_is_refused_in_todays_notice() {
    let dir = TempDir::new("read-gone");
    let mine = write_stencil(&dir, "Mine.vssx");
    let (mut w, held) = window_holding(std::slice::from_ref(&mine));
    open_from_the_flyout(&mut w);
    held.let_go();
    std::fs::remove_file(&mine).unwrap();
    w.rest();
    assert!(opened_ids(&w).is_empty() && reading(&w).is_empty());
    let notice = w.state().notice().unwrap_or("no notice").to_owned();
    assert!(notice.starts_with("The stencil could not be opened: "), "{notice}");
    assert_eq!(w.state().ui_panics(), 0);
}
