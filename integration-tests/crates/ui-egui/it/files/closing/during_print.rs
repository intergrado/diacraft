//! Closing the window while a print is being made, to a PDF or a printer: the window waits for the print and then closes, a second close asks, and a failed print is told.

use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

use diacraft_ui_egui::{ControlRequest, PreviewHold, PrintCancel, PrintJob, PrintService, PrinterInfo};
use egui::{Key, Modifiers, ViewportCommand, ViewportEvent, ViewportId};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::edit::text::editing::{edit_window_with, key_without_waiting};
use crate::support::{Rest, TempDir, Window, call, commands, controlled_with, press};

/// How long a held print may take to end once it is let go: the job of a test that hangs is a failure and not a run that never ends.
const JOB_BOUND: Duration = Duration::from_secs(30);

/// A door a test holds shut and opens, that the printer's thread waits at for at most twenty seconds.
#[derive(Default)]
struct Gate {
    open: Mutex<bool>,
    changed: Condvar,
}

/// The system's printing, faked, whose job waits at `gate` until the test lets it go or cancels it.
struct HeldPrinter {
    gate: Arc<Gate>,
    refuses: Option<String>,
    sent: Mutex<Vec<PrintJob>>,
}

impl Gate {
    fn shut() -> Arc<Gate> {
        Arc::new(Gate::default())
    }

    fn release(&self) {
        *self.open.lock().unwrap() = true;
        self.changed.notify_all();
    }

    fn wait(&self) {
        let open = self.open.lock().unwrap();
        let _ = self.changed.wait_timeout_while(open, Duration::from_secs(20), |open| !*open).unwrap();
    }
}

impl HeldPrinter {
    fn jobs(&self) -> Vec<PrintJob> {
        self.sent.lock().unwrap().clone()
    }
}

impl PrintService for HeldPrinter {
    fn printers(&self) -> Vec<PrinterInfo> {
        vec![PrinterInfo { name: "Office".to_owned(), label: "Office laser".to_owned(), default: true }]
    }

    fn submit(&self, _pdf: &[u8], job: &PrintJob, cancel: &PrintCancel) -> Result<String, String> {
        let opened = Arc::clone(&self.gate);
        cancel.on_cancel(move || opened.release());
        self.gate.wait();
        if cancel.is_cancelled() {
            return Err("the print job was cancelled before anything was sent to the printer".to_owned());
        }
        if let Some(why) = &self.refuses {
            return Err(why.clone());
        }
        let mut sent = self.sent.lock().unwrap();
        sent.push(job.clone());
        Ok(format!("request id is Office-{}", sent.len()))
    }
}

fn held_printer(refuses: Option<&str>) -> Arc<HeldPrinter> {
    Arc::new(HeldPrinter { gate: Gate::shut(), refuses: refuses.map(str::to_owned), sent: Mutex::new(Vec::new()) })
}

/// A window whose PDF print waits at the hold given back, with the PDF destination chosen.
fn held_pdf_window() -> (Window, Arc<PreviewHold>) {
    let hold = PreviewHold::closed();
    let held = Arc::clone(&hold);
    let mut w = edit_window_with([1400.0, 900.0], move |app| app.with_print_hold(held));
    w.state_mut().execute("print.set", &json!({"printer": "pdf"})).unwrap();
    (w, hold)
}

/// A window with the faked printer at the front of its list, with Print open and Office chosen.
fn held_printer_window(service: &Arc<HeldPrinter>) -> Window {
    let service = Arc::clone(service);
    let mut w = edit_window_with([1400.0, 900.0], move |app| app.with_print_service(service));
    w.state_mut().execute("window.backstage", &json!({"page": "Print"})).unwrap();
    w.rest();
    w.state_mut().execute("print.set", &json!({"printer": "Office"})).unwrap();
    w
}

/// Frames until the PDF print named for `target` is under way.
fn begin_pdf_print(w: &mut Window, target: &Path) {
    w.state_mut().execute("print.start", &json!({"path": target.to_str().unwrap()})).unwrap();
    let start = Instant::now();
    while !w.state().printing_now() {
        assert!(start.elapsed() < JOB_BOUND, "the print did not begin");
        w.step();
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Frames until the print to the printer is under way.
fn begin_printer_print(w: &mut Window) {
    w.state_mut().execute("print.start", &json!({})).unwrap();
    let start = Instant::now();
    while !w.state().printing_now() {
        assert!(start.elapsed() < JOB_BOUND, "the print did not begin");
        w.step();
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// The window's close as the title bar, the system or Cmd+Q asks for it, and what the frame sent in answer.
fn ask_to_close(w: &mut Window) -> Vec<ViewportCommand> {
    w.input_mut().viewports.entry(ViewportId::ROOT).or_default().events.push(ViewportEvent::Close);
    w.step();
    commands(w)
}

/// Frames until the print under way has ended and the window has answered, and every viewport command sent meanwhile.
fn end_print(w: &mut Window) -> Vec<ViewportCommand> {
    let start = Instant::now();
    let mut sent = Vec::new();
    while w.state().printing_now() {
        assert!(start.elapsed() < JOB_BOUND, "the print did not end");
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

/// Lets the held PDF print go, and gives every viewport command sent until it has ended and the window has answered.
fn let_go_pdf(w: &mut Window, hold: &PreviewHold) -> Vec<ViewportCommand> {
    hold.open();
    end_print(w)
}

/// Lets the held printer job go, and gives every viewport command sent until it has ended and the window has answered.
fn let_go_printer(w: &mut Window, service: &HeldPrinter) -> Vec<ViewportCommand> {
    service.gate.release();
    end_print(w)
}

fn closed(sent: &[ViewportCommand]) -> bool {
    sent.contains(&ViewportCommand::Close)
}

fn held_back(sent: &[ViewportCommand]) -> bool {
    sent.contains(&ViewportCommand::CancelClose)
}

/// Frames aside, until the thread of a print that was let go has ended: it keeps the hold to its end. The window and the test hold the hold, and no other.
fn wait_for_the_job_thread(hold: &Arc<PreviewHold>) {
    let start = Instant::now();
    while Arc::strong_count(hold) > 2 {
        assert!(start.elapsed() < JOB_BOUND, "the print's thread did not end");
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
fn a_close_with_a_pdf_print_under_way_waits_for_the_print_and_then_closes() {
    let dir = TempDir::new("close-print-pdf");
    let target = dir.file("plan.pdf");
    let (mut w, hold) = held_pdf_window();
    assert!(!w.state().is_dirty());
    begin_pdf_print(&mut w, &target);
    let sent = ask_to_close(&mut w);
    assert!(held_back(&sent) && !closed(&sent), "{sent:?}");
    w.step();
    assert!(!w.state().prompt_open());
    assert_eq!(w.state().notice(), Some("Waiting for plan.pdf to be printed before closing..."));
    assert!(!target.exists());
    let sent = let_go_pdf(&mut w, &hold);
    assert!(std::fs::read(&target).unwrap().starts_with(b"%PDF"), "the PDF is written");
    assert!(closed(&sent), "and the window closes by itself: {sent:?}");
}

#[test]
fn a_close_with_a_printer_under_way_waits_for_the_print_and_then_closes() {
    let service = held_printer(None);
    let mut w = held_printer_window(&service);
    assert!(!w.state().is_dirty());
    begin_printer_print(&mut w);
    let sent = ask_to_close(&mut w);
    assert!(held_back(&sent) && !closed(&sent), "{sent:?}");
    w.step();
    assert!(!w.state().prompt_open());
    assert_eq!(w.state().notice(), Some("Waiting for Drawing1 to be printed before closing..."));
    assert!(service.jobs().is_empty(), "nothing is with the printer yet");
    let sent = let_go_printer(&mut w, &service);
    assert_eq!(service.jobs().len(), 1, "the job reaches the printer");
    assert!(closed(&sent), "and the window closes by itself: {sent:?}");
}

#[test]
fn a_pdf_print_that_fails_while_the_close_waits_leaves_the_window_open_and_says_why() {
    let dir = TempDir::new("close-print-pdf-fails");
    let target = dir.file("nowhere").join("plan.pdf");
    let (mut w, hold) = held_pdf_window();
    begin_pdf_print(&mut w, &target);
    assert!(held_back(&ask_to_close(&mut w)));
    let sent = let_go_pdf(&mut w, &hold);
    assert!(!closed(&sent), "the window stays: {sent:?}");
    let words = w.state().open_error().expect("the failure is shown").to_owned();
    assert!(words.starts_with("Drawing1 was not printed to plan.pdf."), "{words}");
    assert!(w.state().notice().is_none_or(|n| !n.starts_with("Waiting for")), "{:?}", w.state().notice());
    let sent = ask_to_close(&mut w);
    assert!(!held_back(&sent), "with nothing under way a close closes at once: {sent:?}");
}

#[test]
fn a_printer_print_that_fails_while_the_close_waits_leaves_the_window_open_and_says_why() {
    let service = held_printer(Some("the printer is offline"));
    let mut w = held_printer_window(&service);
    begin_printer_print(&mut w);
    assert!(held_back(&ask_to_close(&mut w)));
    let sent = let_go_printer(&mut w, &service);
    assert!(!closed(&sent), "the window stays: {sent:?}");
    assert_eq!(w.state().open_error(), Some("Drawing1 was not printed to Office laser. The printer is offline."));
    assert!(w.state().notice().is_none_or(|n| !n.starts_with("Waiting for")), "{:?}", w.state().notice());
    let sent = ask_to_close(&mut w);
    assert!(!held_back(&sent), "with nothing under way a close closes at once: {sent:?}");
}

#[test]
fn a_second_close_during_a_pdf_print_asks_and_wait_the_default_goes_on_waiting() {
    let dir = TempDir::new("close-print-pdf-wait");
    let target = dir.file("plan.pdf");
    for answer in ["button", "escape", "enter"] {
        let (mut w, hold) = held_pdf_window();
        begin_pdf_print(&mut w, &target);
        ask_to_close(&mut w);
        let sent = ask_to_close(&mut w);
        assert!(held_back(&sent) && !closed(&sent), "{sent:?}");
        w.step();
        assert!(w.query_by_label("plan.pdf is still being printed. Close without it?").is_some(), "the question is up ({answer})");
        match answer {
            "button" => press(&mut w, "closewait.wait"),
            "escape" => press_key(&mut w, Key::Escape),
            _ => press_key(&mut w, Key::Enter),
        }
        assert!(w.state().element("closewait.wait").is_none(), "the question is gone ({answer})");
        assert!(!target.exists(), "nothing was written and nothing closed yet");
        let sent = let_go_pdf(&mut w, &hold);
        assert!(target.exists() && closed(&sent), "it still waits, writes and closes ({answer}): {sent:?}");
        std::fs::remove_file(&target).unwrap();
    }
}

#[test]
fn a_second_close_during_a_printer_print_asks_and_wait_the_default_goes_on_waiting() {
    for answer in ["button", "escape", "enter"] {
        let service = held_printer(None);
        let mut w = held_printer_window(&service);
        begin_printer_print(&mut w);
        ask_to_close(&mut w);
        let sent = ask_to_close(&mut w);
        assert!(held_back(&sent) && !closed(&sent), "{sent:?}");
        w.step();
        assert!(w.query_by_label("Drawing1 is still being printed. Close without it?").is_some(), "the question is up ({answer})");
        match answer {
            "button" => press(&mut w, "closewait.wait"),
            "escape" => press_key(&mut w, Key::Escape),
            _ => press_key(&mut w, Key::Enter),
        }
        assert!(w.state().element("closewait.wait").is_none(), "the question is gone ({answer})");
        assert!(service.jobs().is_empty(), "nothing has reached the printer yet");
        let sent = let_go_printer(&mut w, &service);
        assert_eq!(service.jobs().len(), 1, "it still waits and prints ({answer})");
        assert!(closed(&sent), "and closes: {sent:?}");
    }
}

#[test]
fn a_second_close_answered_close_during_a_pdf_print_closes_without_the_file_and_leaves_an_old_one_whole() {
    let dir = TempDir::new("close-print-pdf-anyway");
    let target = dir.file("plan.pdf");
    std::fs::write(&target, b"old").unwrap();
    let (mut w, hold) = held_pdf_window();
    begin_pdf_print(&mut w, &target);
    ask_to_close(&mut w);
    ask_to_close(&mut w);
    w.step();
    let at = w.state().element("closewait.close").expect("Close is offered").rect.center();
    let sent = crate::support::click(&mut w, at);
    assert!(closed(&sent), "the window closes: {sent:?}");
    assert!(!w.state().printing_now(), "the print is let go");
    hold.open();
    wait_for_the_job_thread(&hold);
    assert_eq!(std::fs::read(&target).unwrap(), b"old", "the old file is as it was");
    assert_eq!(files_in(dir.path()), ["plan.pdf"], "no half file and no temporary file");
}

#[test]
fn a_second_close_answered_close_during_a_printer_print_closes_without_the_job() {
    let service = held_printer(None);
    let mut w = held_printer_window(&service);
    begin_printer_print(&mut w);
    ask_to_close(&mut w);
    ask_to_close(&mut w);
    w.step();
    let at = w.state().element("closewait.close").expect("Close is offered").rect.center();
    let sent = crate::support::click(&mut w, at);
    assert!(closed(&sent), "the window closes: {sent:?}");
    assert!(!w.state().printing_now(), "the job is let go");
    for _ in 0..4 {
        w.step();
    }
    assert!(service.jobs().is_empty(), "nothing reaches the printer");
}

#[test]
fn an_edit_made_while_the_close_waits_for_a_print_is_asked_about_after_it() {
    let dir = TempDir::new("close-print-edit");
    let target = dir.file("plan.pdf");
    let (mut w, hold) = held_pdf_window();
    begin_pdf_print(&mut w, &target);
    assert!(held_back(&ask_to_close(&mut w)));
    w.state_mut().execute("page.add", &json!({"name": "More"})).unwrap();
    let sent = let_go_pdf(&mut w, &hold);
    assert!(target.exists() && !closed(&sent), "the new page is not dropped: {sent:?}");
    assert!(w.state().prompt_open(), "it is asked about");
}

#[test]
fn a_pdf_print_that_fails_while_the_drawing_is_asked_about_leaves_the_window_open_after_the_answer() {
    let dir = TempDir::new("close-print-fails-asked");
    let (mut w, hold) = held_pdf_window();
    w.state_mut().execute("page.add", &json!({"name": "More"})).unwrap();
    begin_pdf_print(&mut w, &dir.file("nowhere").join("plan.pdf"));
    ask_to_close(&mut w);
    w.step();
    assert!(w.state().prompt_open());
    let_go_pdf(&mut w, &hold);
    let at = w.state().element("prompt.dont_save").expect("the question stays up").rect.center();
    let sent = crate::support::click(&mut w, at);
    assert!(!closed(&sent), "the failed print is seen before anything closes: {sent:?}");
    w.step();
    assert!(w.state().open_error().is_some_and(|words| words.starts_with("Drawing1 was not printed to plan.pdf.")), "{:?}", w.state().open_error());
}

/// A window with a control channel whose PDF print waits at the hold given back, with a new drawing and the PDF destination chosen.
fn controlled_pdf_window() -> (Window, Sender<ControlRequest>, Arc<PreviewHold>) {
    let hold = PreviewHold::closed();
    let held = Arc::clone(&hold);
    let (mut w, tx) = controlled_with(move |app| app.with_print_hold(held));
    // A window with a control channel starts with no drawing: there is nothing to print until one is made.
    w.state_mut().execute("file.new", &json!({})).expect("a new drawing");
    w.step();
    w.state_mut().execute("print.set", &json!({"printer": "pdf"})).unwrap();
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
fn a_programs_quit_waits_for_the_print_and_asks_nothing() {
    let dir = TempDir::new("close-print-quit");
    let target = dir.file("plan.pdf");
    let (mut w, tx, hold) = controlled_pdf_window();
    w.state_mut().execute("page.add", &json!({"name": "More"})).unwrap();
    begin_pdf_print(&mut w, &target);
    let sent = quit(&mut w, &tx);
    assert!(held_back(&sent) && !closed(&sent), "{sent:?}");
    assert!(!w.state().prompt_open(), "a program is not asked");
    let sent = let_go_pdf(&mut w, &hold);
    assert!(target.exists() && closed(&sent), "{sent:?}");
    assert!(!held_back(&ask_to_close(&mut w)), "the close it sent goes through");
}

#[test]
fn a_programs_quit_whose_print_fails_leaves_the_window_open_and_can_be_asked_again() {
    let dir = TempDir::new("close-print-quit-fails");
    let (mut w, tx, hold) = controlled_pdf_window();
    begin_pdf_print(&mut w, &dir.file("nowhere").join("plan.pdf"));
    assert!(held_back(&quit(&mut w, &tx)));
    let sent = let_go_pdf(&mut w, &hold);
    assert!(!closed(&sent), "{sent:?}");
    assert!(!w.state().quit_requested(), "the quit is over");
    assert!(!held_back(&quit(&mut w, &tx)), "and another one closes");
}
