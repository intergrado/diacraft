//! Closing the window while an export or a report is being written: the window waits for the file and then closes, a second close asks, and no half file is left.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use diacraft_ui_egui::{Browser, ControlRequest, Delivered, ExportPicker, FileHost, PageHost, PreviewHold};
use egui::{Key, Modifiers, ViewportCommand, ViewportEvent, ViewportId};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::dialogs::reports::shape_reports::{asset_file, choose_csv, file_text, fixture_r, open_step, run_state};
use crate::edit::text::editing::{edit_window_with, key_without_waiting};
use crate::host::{file_host, page_host};
use crate::panes::effects_pane::type_in;
use crate::support::{Rest, TempDir, Window, call, commands, controlled_with, press};

/// How long a held job may take to end once it is let go: the job of a test that hangs is a failure and not a run that never ends.
const JOB_BOUND: Duration = Duration::from_secs(30);

/// A window whose exports wait at the hold given back and whose Export dialog answers `target`.
pub(crate) fn held_window(target: Option<PathBuf>) -> (Window, Arc<PreviewHold>) {
    let hold = PreviewHold::closed();
    let held = Arc::clone(&hold);
    let picker: ExportPicker = Arc::new(move |_| target.clone());
    let w = edit_window_with([1400.0, 900.0], move |app| app.with_export_hold(held).with_export_picker(picker));
    (w, hold)
}

/// Frames until the export the Export dialog has answered with is under way.
pub(crate) fn begin_export(w: &mut Window) {
    let ctx = w.ctx.clone();
    w.state_mut().export_dialog(&ctx);
    let start = Instant::now();
    while !w.state().exporting_now() {
        assert!(start.elapsed() < JOB_BOUND, "the export did not begin");
        w.step();
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// The report's step opened on the asset report with CSV file chosen and `out` typed, and OK pressed: the job has begun and is held.
fn begin_report(w: &mut Window, out: &Path) {
    open_step(w, "asset-report");
    choose_csv(w);
    type_in(w, "runreport.path", out.to_str().unwrap());
    press(w, "runreport.ok");
}

/// The window's close as the title bar, the system or Cmd+Q asks for it, and what the frame sent in answer.
pub(crate) fn ask_to_close(w: &mut Window) -> Vec<ViewportCommand> {
    w.input_mut().viewports.entry(ViewportId::ROOT).or_default().events.push(ViewportEvent::Close);
    w.step();
    commands(w)
}

/// Lets the held job go, and gives every viewport command sent until it has ended and the window has answered.
pub(crate) fn let_go(w: &mut Window, hold: &PreviewHold) -> Vec<ViewportCommand> {
    hold.open();
    let start = Instant::now();
    let mut sent = Vec::new();
    while w.state().exporting_now() {
        assert!(start.elapsed() < JOB_BOUND, "the export did not end");
        w.step();
        sent.extend(commands(w));
        std::thread::sleep(Duration::from_millis(2));
    }
    for _ in 0..4 {
        w.step();
        sent.extend(commands(w));
    }
    sent
}

fn closed(sent: &[ViewportCommand]) -> bool {
    sent.contains(&ViewportCommand::Close)
}

fn held_back(sent: &[ViewportCommand]) -> bool {
    sent.contains(&ViewportCommand::CancelClose)
}

/// Frames aside, until the thread of a job that was let go has ended: it keeps the hold to its end. The window and the test hold the hold, and no other.
fn wait_for_the_job_thread(hold: &Arc<PreviewHold>) {
    let start = Instant::now();
    while Arc::strong_count(hold) > 2 {
        assert!(start.elapsed() < JOB_BOUND, "the job's thread did not end");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// The names of the files in `dir`: a temporary file left behind would be one of them.
fn files_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

fn press_key(w: &mut Window, key: Key) {
    key_without_waiting(w, key, Modifiers::NONE);
    w.step();
}

#[test]
fn a_close_with_an_export_under_way_waits_for_the_file_and_then_closes() {
    let dir = TempDir::new("close-export");
    let target = dir.file("page.svg");
    let (mut w, hold) = held_window(Some(target.clone()));
    assert!(!w.state().is_dirty());
    begin_export(&mut w);
    let sent = ask_to_close(&mut w);
    assert!(held_back(&sent) && !closed(&sent), "{sent:?}");
    w.step();
    assert!(!w.state().prompt_open());
    assert_eq!(w.state().notice(), Some("Waiting for page.svg to be written before closing..."));
    assert!(!target.exists());
    let sent = let_go(&mut w, &hold);
    assert!(std::fs::read(&target).unwrap().starts_with(b"<?xml"), "the file is written");
    assert!(closed(&sent), "and the window closes by itself: {sent:?}");
}

#[test]
fn a_close_with_a_csv_report_under_way_waits_for_the_file_and_then_closes() {
    let dir = TempDir::new("close-report");
    let out = dir.file("a.csv");
    let (mut w, hold) = held_window(None);
    fixture_r(&mut w);
    w.state_mut().execute("file.save_as", &json!({"path": dir.file("d.diacraft").to_str().unwrap()})).unwrap();
    begin_report(&mut w, &out);
    let sent = ask_to_close(&mut w);
    assert!(held_back(&sent) && !closed(&sent), "{sent:?}");
    w.step();
    assert_eq!(w.state().notice(), Some("Waiting for a.csv to be written before closing..."));
    let sent = let_go(&mut w, &hold);
    assert_eq!(file_text(&out), asset_file());
    assert!(closed(&sent), "{sent:?}");
}

#[test]
fn a_second_close_asks_and_wait_the_default_goes_on_waiting() {
    let dir = TempDir::new("close-wait");
    let target = dir.file("page.svg");
    for answer in ["button", "escape", "enter"] {
        let (mut w, hold) = held_window(Some(target.clone()));
        begin_export(&mut w);
        ask_to_close(&mut w);
        let sent = ask_to_close(&mut w);
        assert!(held_back(&sent) && !closed(&sent), "{sent:?}");
        w.step();
        assert!(w.query_by_label("page.svg is still being written. Close without it?").is_some(), "the question is up ({answer})");
        match answer {
            "button" => press(&mut w, "closewait.wait"),
            "escape" => press_key(&mut w, Key::Escape),
            _ => press_key(&mut w, Key::Enter),
        }
        assert!(w.state().element("closewait.wait").is_none(), "the question is gone ({answer})");
        assert!(!target.exists(), "nothing was written and nothing closed yet");
        let sent = let_go(&mut w, &hold);
        assert!(target.exists() && closed(&sent), "it still waits, writes and closes ({answer}): {sent:?}");
        std::fs::remove_file(&target).unwrap();
    }
}

#[test]
fn a_second_close_answered_close_closes_without_the_file_and_leaves_an_old_one_whole() {
    let dir = TempDir::new("close-anyway");
    let target = dir.file("page.svg");
    std::fs::write(&target, b"old").unwrap();
    let (mut w, hold) = held_window(Some(target.clone()));
    begin_export(&mut w);
    ask_to_close(&mut w);
    ask_to_close(&mut w);
    w.step();
    let at = w.state().element("closewait.close").expect("Close is offered").rect.center();
    let sent = crate::support::click(&mut w, at);
    assert!(closed(&sent), "the window closes: {sent:?}");
    assert!(!w.state().exporting_now(), "the job is let go");
    let sent = let_go(&mut w, &hold);
    wait_for_the_job_thread(&hold);
    assert_eq!(std::fs::read(&target).unwrap(), b"old", "the old file is as it was");
    assert_eq!(files_in(dir.path()), ["page.svg"], "no half file and no temporary file: {sent:?}");
}

#[test]
fn an_export_that_fails_while_the_close_waits_leaves_the_window_open_and_says_why() {
    let dir = TempDir::new("close-fails");
    let (mut w, hold) = held_window(Some(dir.file("nowhere").join("page.svg")));
    begin_export(&mut w);
    assert!(held_back(&ask_to_close(&mut w)));
    let sent = let_go(&mut w, &hold);
    assert!(!closed(&sent), "the window stays: {sent:?}");
    let words = w.state().open_error().expect("the failure is shown").to_owned();
    assert!(words.starts_with("page.svg was not exported."), "{words}");
    assert!(w.state().notice().is_none_or(|n| !n.starts_with("Waiting for")), "{:?}", w.state().notice());
    let sent = ask_to_close(&mut w);
    assert!(!held_back(&sent), "with nothing under way a close closes at once: {sent:?}");
}

#[test]
fn a_report_that_matches_nothing_while_the_close_waits_leaves_the_window_open() {
    let dir = TempDir::new("close-nothing");
    let out = dir.file("a.csv");
    let (mut w, hold) = held_window(None);
    begin_report(&mut w, &out);
    assert!(held_back(&ask_to_close(&mut w)));
    let sent = let_go(&mut w, &hold);
    assert!(!closed(&sent), "nothing was written, so the person is told: {sent:?}");
    assert!(run_state(&w)["message"].as_str().is_some_and(|m| !m.is_empty()), "{}", run_state(&w));
    assert!(!out.exists());
}

#[test]
fn an_unsaved_drawing_is_asked_about_first_and_then_the_export_is_waited_for() {
    let dir = TempDir::new("close-unsaved");
    let target = dir.file("page.svg");
    let (mut w, hold) = held_window(Some(target.clone()));
    w.state_mut().execute("page.add", &json!({"name": "More"})).unwrap();
    begin_export(&mut w);
    let sent = ask_to_close(&mut w);
    assert!(held_back(&sent), "{sent:?}");
    w.step();
    assert!(w.state().prompt_open(), "the drawing is asked about first");
    let at = w.state().element("prompt.dont_save").expect("Don't Save is offered").rect.center();
    let sent = crate::support::click(&mut w, at);
    assert!(!closed(&sent), "the export is still under way: {sent:?}");
    w.step();
    assert_eq!(w.state().notice(), Some("Waiting for page.svg to be written before closing..."));
    let sent = let_go(&mut w, &hold);
    assert!(target.exists() && closed(&sent), "{sent:?}");
}

#[test]
fn an_export_that_fails_while_the_drawing_is_asked_about_leaves_the_window_open_after_the_answer() {
    let dir = TempDir::new("close-fails-asked");
    let (mut w, hold) = held_window(Some(dir.file("nowhere").join("page.svg")));
    w.state_mut().execute("page.add", &json!({"name": "More"})).unwrap();
    begin_export(&mut w);
    ask_to_close(&mut w);
    w.step();
    assert!(w.state().prompt_open());
    let_go(&mut w, &hold);
    let at = w.state().element("prompt.dont_save").expect("the question stays up").rect.center();
    let sent = crate::support::click(&mut w, at);
    assert!(!closed(&sent), "the failed export is seen before anything closes: {sent:?}");
    w.step();
    assert!(w.state().open_error().is_some_and(|words| words.starts_with("page.svg was not exported.")), "{:?}", w.state().open_error());
}

#[test]
fn an_edit_made_while_the_close_waits_is_asked_about_before_the_window_closes() {
    let dir = TempDir::new("close-edit");
    let target = dir.file("page.svg");
    let (mut w, hold) = held_window(Some(target.clone()));
    begin_export(&mut w);
    assert!(held_back(&ask_to_close(&mut w)));
    w.state_mut().execute("page.add", &json!({"name": "More"})).unwrap();
    let sent = let_go(&mut w, &hold);
    assert!(target.exists() && !closed(&sent), "the new page is not dropped: {sent:?}");
    assert!(w.state().prompt_open(), "it is asked about");
}

#[test]
fn the_second_of_two_exports_in_a_row_is_waited_for() {
    let dir = TempDir::new("close-two");
    let (one, two) = (dir.file("one.svg"), dir.file("two.svg"));
    let next = Arc::new(std::sync::Mutex::new(vec![two.clone(), one.clone()]));
    let hold = PreviewHold::closed();
    let held = Arc::clone(&hold);
    let picker: ExportPicker = Arc::new(move |_| next.lock().unwrap().pop());
    let mut w = edit_window_with([1400.0, 900.0], move |app| app.with_export_hold(held).with_export_picker(picker));
    begin_export(&mut w);
    let_go(&mut w, &hold);
    assert!(one.exists());
    hold.close();
    begin_export(&mut w);
    assert!(held_back(&ask_to_close(&mut w)));
    assert!(!two.exists());
    let sent = let_go(&mut w, &hold);
    assert!(two.exists() && closed(&sent), "{sent:?}");
}

#[test]
fn with_nothing_under_way_the_window_closes_at_once() {
    let (mut w, _hold) = held_window(None);
    let sent = ask_to_close(&mut w);
    assert!(!held_back(&sent), "{sent:?}");
}

/// A window with a control channel whose exports wait at the hold and whose Export dialog answers `target`.
fn controlled_and_held(target: PathBuf) -> (Window, Sender<ControlRequest>, Arc<PreviewHold>) {
    let hold = PreviewHold::closed();
    let held = Arc::clone(&hold);
    let picker: ExportPicker = Arc::new(move |_| Some(target.clone()));
    let (mut w, tx) = controlled_with(move |app| app.with_export_hold(held).with_export_picker(picker));
    // A window with a control channel starts with no drawing: there is nothing to export until one is made.
    w.state_mut().execute("file.new", &json!({})).expect("a new drawing");
    w.step();
    (w, tx, hold)
}

/// `app.quit` and the close it makes, as the desktop's window sees it: the command, then the close that follows.
fn quit(w: &mut Window, tx: &Sender<ControlRequest>) -> Vec<ViewportCommand> {
    call(w, tx, "app.quit", json!({})).expect("app.quit answers");
    w.advance(Duration::from_secs(5));
    w.step();
    assert!(closed(&commands(w)), "app.quit asks the window to close");
    ask_to_close(w)
}

#[test]
fn a_programs_quit_waits_for_the_export_and_asks_nothing() {
    let dir = TempDir::new("close-quit");
    let target = dir.file("page.svg");
    let (mut w, tx, hold) = controlled_and_held(target.clone());
    w.state_mut().execute("page.add", &json!({"name": "More"})).unwrap();
    begin_export(&mut w);
    let sent = quit(&mut w, &tx);
    assert!(held_back(&sent) && !closed(&sent), "{sent:?}");
    assert!(!w.state().prompt_open(), "a program is not asked");
    let sent = let_go(&mut w, &hold);
    assert!(target.exists() && closed(&sent), "{sent:?}");
    assert!(!held_back(&ask_to_close(&mut w)), "the close it sent goes through");
}

#[test]
fn a_programs_quit_whose_export_fails_leaves_the_window_open_and_can_be_asked_again() {
    let dir = TempDir::new("close-quit-fails");
    let (mut w, tx, hold) = controlled_and_held(dir.file("nowhere").join("page.svg"));
    begin_export(&mut w);
    assert!(held_back(&quit(&mut w, &tx)));
    let sent = let_go(&mut w, &hold);
    assert!(!closed(&sent), "{sent:?}");
    assert!(!w.state().quit_requested(), "the quit is over");
    assert!(!held_back(&quit(&mut w, &tx)), "and another one closes");
}

#[test]
fn a_programs_quit_during_the_persons_wait_takes_it_over_and_asks_nothing() {
    let dir = TempDir::new("close-quit-over");
    let target = dir.file("page.svg");
    let (mut w, tx, hold) = controlled_and_held(target.clone());
    begin_export(&mut w);
    assert!(held_back(&ask_to_close(&mut w)));
    let sent = quit(&mut w, &tx);
    assert!(held_back(&sent) && !closed(&sent), "{sent:?}");
    w.step();
    assert!(w.state().element("closewait.wait").is_none(), "a program's quit is not the person's second close");
    let sent = let_go(&mut w, &hold);
    assert!(target.exists() && closed(&sent), "{sent:?}");
}

#[test]
fn after_a_quit_that_came_to_nothing_the_persons_close_asks_about_unsaved_changes() {
    let dir = TempDir::new("close-quit-nothing");
    let (mut w, tx, hold) = controlled_and_held(dir.file("nowhere").join("page.svg"));
    begin_export(&mut w);
    assert!(held_back(&ask_to_close(&mut w)));
    quit(&mut w, &tx);
    let sent = let_go(&mut w, &hold);
    assert!(!closed(&sent), "{sent:?}");
    assert!(!w.state().quit_requested(), "the quit is over with the wait");
    w.state_mut().execute("page.add", &json!({"name": "More"})).unwrap();
    let sent = ask_to_close(&mut w);
    assert!(held_back(&sent), "the new page is not dropped: {sent:?}");
    w.step();
    assert!(w.state().prompt_open(), "it is asked about");
}

/// A page that hands files over and answers when the test says so.
fn delaying_files() -> Arc<file_host::Page> {
    let mut files = file_host::Page::new();
    Arc::get_mut(&mut files).expect("nothing else holds the page yet").delay_delivery = true;
    files
}

/// A window in a page of a browser that hands files over, whose hand-over waits for `files` to answer.
fn page_window(files: &Arc<file_host::Page>, page: &Arc<page_host::Page>) -> Window {
    let host: Arc<dyn FileHost> = files.clone();
    let page: Arc<dyn PageHost> = page.clone();
    let mut w = edit_window_with([1400.0, 900.0], move |app| app.with_file_host(host).with_page_host(page));
    fixture_r(&mut w);
    w.state_mut().execute("file.save_as", &json!({"path": "d.diacraft"})).unwrap();
    w.step();
    open_step(&mut w, "asset-report");
    choose_csv(&mut w);
    type_in(&mut w, "runreport.path", "a.csv");
    w
}

/// Presses OK in the Run Report step: the job waits for the frames that draw its notice.
fn press_ok(w: &mut Window) {
    let ok = w.state().element("runreport.ok").expect("OK is drawn").rect.center();
    crate::support::click(w, ok);
    assert!(w.state().exporting_now());
}

/// Frames until the job has ended and the file is being handed over.
fn run_the_job(w: &mut Window) {
    let start = Instant::now();
    while w.state().exporting_now() {
        assert!(start.elapsed() < JOB_BOUND, "the export did not end");
        w.step();
    }
    w.step();
}

#[test]
fn in_the_browser_the_close_waits_until_the_file_is_handed_over_and_the_page_asks_before_it_is_left() {
    let _memory = file_host::Memory::on();
    let files = delaying_files();
    let page = page_host::Page::new(Browser::Chromium);
    let mut w = page_window(&files, &page);
    assert!(!page.guard_on(), "a saved drawing: the page is left without a question");
    press_ok(&mut w);
    w.state_mut().execute("app.closeWindow", &json!({})).unwrap();
    w.step();
    assert_eq!(page.closes(), 0, "the window waits");
    assert!(page.guard_on(), "the browser asks before the page is left while the file is being written");
    run_the_job(&mut w);
    assert_eq!(page.closes(), 0, "the browser has not handed the file over yet");
    assert!(page.guard_on());
    let answer = files.delivery_answers.lock().unwrap().pop_front().expect("the file is handed over");
    answer.send(Ok(Delivered::Downloaded)).unwrap();
    w.step();
    w.step();
    assert_eq!(page.closes(), 1, "it closes by itself");
    assert_eq!(page.guard_at_close(), [false], "and the browser asks no second question");
}

#[test]
fn in_the_browser_a_second_close_can_close_without_the_file() {
    let _memory = file_host::Memory::on();
    let files = delaying_files();
    let page = page_host::Page::new(Browser::Chromium);
    let mut w = page_window(&files, &page);
    press_ok(&mut w);
    w.state_mut().execute("app.closeWindow", &json!({})).unwrap();
    w.step();
    w.state_mut().execute("app.closeWindow", &json!({})).unwrap();
    w.step();
    w.step();
    let at = w.state().element("closewait.close").expect("the question is up").rect.center();
    crate::support::click(&mut w, at);
    w.step();
    assert_eq!(page.closes(), 1);
    assert_eq!(page.guard_at_close(), [false]);
    assert!(!w.state().exporting_now());
}

/// The window with the question a second close asks. The browser's, whose hand-over is not answered: no thread of the window is left to wait for (the help's tests open it).
pub(crate) fn question_open() -> Window {
    let _memory = file_host::Memory::on();
    let files = delaying_files();
    let page = page_host::Page::new(Browser::Chromium);
    let mut w = page_window(&files, &page);
    press_ok(&mut w);
    run_the_job(&mut w);
    for _ in 0..2 {
        w.state_mut().execute("app.closeWindow", &json!({})).unwrap();
        w.step();
    }
    w.step();
    w
}
