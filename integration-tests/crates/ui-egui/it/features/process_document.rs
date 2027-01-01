//! Process Document: the card with the pages, what to tell of each and the type of file, the choices the drawing keeps and the file it writes.

mod by_type;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use diacraft_engine::Session;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{DiacraftApp, ExportPicker, FileHost, FileOpener, PreviewHold};
use egui::accesskit::Role;
use egui::{Key, Modifiers, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window_with, key, type_text};
use crate::files::saving::ctrl;
use crate::host::file_host::{Memory, Page};
use crate::panes::panes::{click_on, undo};
use crate::support::{Rest, TempDir, Window, move_to, press, run_command, scroll_bars, window};

/// The sentence a window in the browser gives for the Word tile.
const NO_WORD: &str = "The browser version writes a process document as a web page or a PDF. The desktop version writes Word too.";

/// The dialog that answers `path`, and the names it was asked to start with.
fn picker(path: Option<PathBuf>, asked: &Arc<Mutex<Vec<String>>>) -> ExportPicker {
    let asked = Arc::clone(asked);
    Arc::new(move |suggestion| {
        asked.lock().unwrap().push(suggestion);
        path.clone()
    })
}

/// A BPMN task on the page `page`.
fn task(w: &mut Window, page: u32) {
    run_command(w, "shape.drop", json!({"master": "bpmn.task", "page": page, "x": 3.0, "y": 6.0}));
}

/// Pages "Page-1" and "Billing" hold a BPMN task and "Sketch" holds a rectangle. "Page-1" is on view.
fn draw(w: &mut Window) {
    task(w, 1);
    run_command(w, "page.add", json!({"name": "Billing"}));
    task(w, 2);
    run_command(w, "page.add", json!({"name": "Sketch"}));
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": 3, "x": 2.0, "y": 2.0}));
    run_command(w, "page.select", json!({"id": 1}));
}

/// A window on the three pages, whose Export dialog answers `path`.
fn drawn_window(path: Option<PathBuf>, size: [f32; 2]) -> Window {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let picker = picker(path, &asked);
    let mut w = edit_window_with(size, |app| app.with_export_picker(picker));
    draw(&mut w);
    w
}

/// What the card holds, `null` while it is closed.
fn card(w: &Window) -> Value {
    w.state().window_state()["processDocument"].clone()
}

fn open_card(w: &mut Window) {
    run_command(w, "window.processDocument", json!({}));
    assert!(!card(w).is_null(), "the card is open");
}

fn ticks(w: &Window) -> Vec<bool> {
    card(w)["pages"].as_array().unwrap().iter().map(|page| page["ticked"].as_bool().unwrap()).collect()
}

fn element(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn usable(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

/// Whether the last frame painted a line that reads `words`: a tooltip's.
fn painted(w: &Window, words: &str) -> bool {
    fn walk(shape: &egui::Shape, words: &str) -> bool {
        match shape {
            egui::Shape::Text(t) => t.galley.text() == words,
            egui::Shape::Vec(inner) => inner.iter().any(|s| walk(s, words)),
            _ => false,
        }
    }
    w.output().shapes.iter().any(|clipped| walk(&clipped.shape, words))
}

/// Keeps the pointer on the element `name` for longer than a tooltip waits.
fn hover(w: &mut Window, name: &str) {
    let at = element(w, name).center();
    for _ in 0..3 {
        move_to(w, at);
    }
    for _ in 0..90 {
        w.step();
    }
}

/// Presses Save, lets the dialog answer and the report be written.
fn save(w: &mut Window) {
    press(w, "processDocument.save");
    w.rest();
}

/// The text of the file the report was written to.
fn written(path: &std::path::Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{} was not written: {e}", path.display()))
}

#[test]
fn the_tile_opens_the_card_with_the_two_process_pages_ticked_and_the_third_not() {
    let mut w = drawn_window(None, [1280.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Process"}));
    assert!(usable(&w, "ribbon.Process.ProcessDocument"));
    press(&mut w, "ribbon.Process.ProcessDocument");
    w.rest();
    let shown = card(&w);
    let names: Vec<&str> = shown["pages"].as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Page-1", "Billing", "Sketch"], "every foreground page, in the drawing's order");
    assert_eq!(ticks(&w), [true, true, false]);
    assert_eq!(shown["pages"][0]["elements"], 1);
    assert_eq!(shown["chosen"], 2);
    assert_eq!(shown["type"], "html");
    assert_eq!(shown["title"], "Drawing1");
    for name in [
        "title",
        "subtitle",
        "page.1",
        "page.2",
        "page.3",
        "allProcessPages",
        "none",
        "contents",
        "type.html",
        "type.pdf",
        "type.docx",
        "save",
        "cancel",
    ] {
        assert!(w.state().element(&format!("processDocument.{name}")).is_some(), "processDocument.{name} is drawn");
    }
    // From top to bottom, as the card lists them.
    let tops: Vec<f32> = ["title", "subtitle", "page.1", "kind.activities", "order.flow", "landscape", "contents", "type.html", "remember", "save"]
        .iter()
        .map(|name| element(&w, &format!("processDocument.{name}")).min.y)
        .collect();
    assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "{tops:?}");
    assert!(w.state().element("processDocument.paper.a4").is_none(), "paper is a choice of the PDF alone");
    assert!(w.state().element("processDocument.openWhenDone").is_none(), "this window has no way to open a file");
}

#[test]
fn a_drawing_without_bpmn_shapes_has_every_page_ticked() {
    let mut w = edit_window_with([1280.0, 900.0], |app| app);
    run_command(&mut w, "page.add", json!({"name": "Second"}));
    open_card(&mut w);
    assert_eq!(ticks(&w), [true, true]);
    assert_eq!(card(&w)["chosen"], 2);
}

#[test]
fn with_no_drawing_the_tile_is_dim_and_says_why() {
    let app = DiacraftApp::new(Session::new(), None).with_inline_pictures(bundled_drawer());
    let mut w = window(app, [1280.0, 900.0]);
    w.rest();
    assert_eq!(w.state().command_enabled("window.processDocument"), Err("no document open".to_owned()));
    assert!(w.state_mut().execute("window.processDocument", &json!({})).is_err());
}

#[test]
fn none_disables_save_with_the_reason_and_all_process_pages_ticks_them_again() {
    let dir = TempDir::new("pd-none");
    let mut w = drawn_window(Some(dir.file("report.html")), [1280.0, 900.0]);
    open_card(&mut w);
    click_on(&mut w, "processDocument.none");
    assert_eq!(ticks(&w), [false, false, false]);
    assert_eq!(card(&w)["chosen"], 0);
    assert!(!usable(&w, "processDocument.save"));
    assert_eq!(card(&w)["why"], "Choose at least one page.");
    hover(&mut w, "processDocument.save");
    assert!(painted(&w, "Choose at least one page."), "the reason is the tooltip of Save");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(!card(&w).is_null(), "Enter does not save without a page");
    assert!(!dir.file("report.html").exists());
    click_on(&mut w, "processDocument.allProcessPages");
    assert_eq!(ticks(&w), [true, true, false], "the pages that hold BPMN shapes");
    assert!(usable(&w, "processDocument.save"));
    click_on(&mut w, "processDocument.page.3");
    assert_eq!(ticks(&w), [true, true, true]);
    click_on(&mut w, "processDocument.page.1");
    assert_eq!(ticks(&w), [false, true, true]);
}

#[test]
fn save_writes_the_report_of_what_the_card_shows_and_sends_the_windows_words() {
    let dir = TempDir::new("pd-save");
    let target = dir.file("Orders.html");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let picker = picker(Some(target.clone()), &asked);
    let hold = PreviewHold::closed();
    let held = Arc::clone(&hold);
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_export_hold(held).with_export_picker(picker));
    draw(&mut w);
    open_card(&mut w);
    click_on(&mut w, "processDocument.page.2");
    click_on(&mut w, "processDocument.order.name");
    click_on(&mut w, "processDocument.kind.events");
    click_on(&mut w, "processDocument.page.1");
    click_on(&mut w, "processDocument.page.1");
    press(&mut w, "processDocument.save");
    w.rest_holding();
    assert!(card(&w).is_null(), "the card has closed");
    while w.state().exporting_params().is_none() {
        std::thread::sleep(std::time::Duration::from_millis(5));
        w.rest_holding();
    }
    assert_eq!(asked.lock().unwrap().as_slice(), ["Drawing1.html"], "the dialog starts with the drawing's name");
    assert_eq!(w.state().notice(), Some("Writing Orders.html..."));
    let sent = w.state().exporting_params().unwrap();
    assert_eq!(sent["path"], target.to_str().unwrap());
    assert_eq!(sent["pages"], json!([1]));
    assert_eq!(sent["order"], "name");
    assert_eq!(sent["kinds"], json!(["activities", "gateways", "data"]));
    assert_eq!(sent["title"], "Drawing1");
    let options = w.state_mut().execute("process.document_options", &json!({})).unwrap();
    let keys: Vec<&String> = options["words"].as_object().unwrap().keys().collect();
    assert_eq!(sent["words"].as_object().unwrap().keys().collect::<Vec<_>>(), keys, "every word of the report is sent");
    assert_eq!(sent["words"]["contents"], "Contents");
    hold.open();
    w.rest();
    let html = written(&target);
    assert!(html.contains("Page-1") && !html.contains("Billing") && !html.contains("Sketch"), "the ticked page alone");
    assert_eq!(w.state().notice(), Some("Wrote Orders.html: 1 element on 1 page."));
    assert!(w.state().open_error().is_none());
}

#[test]
fn a_pdf_is_written_with_the_paper_chosen() {
    let dir = TempDir::new("pd-pdf");
    let target = dir.file("Orders.pdf");
    let mut w = drawn_window(Some(target.clone()), [1280.0, 900.0]);
    open_card(&mut w);
    click_on(&mut w, "processDocument.type.pdf");
    assert_eq!(card(&w)["type"], "pdf");
    click_on(&mut w, "processDocument.paper.letter");
    assert_eq!(card(&w)["paper"], "letter");
    save(&mut w);
    let pdf = std::fs::read(&target).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    assert_eq!(w.state().notice(), Some("Wrote Orders.pdf: 2 elements on 2 pages."));
    // The type is the session's: the next card starts with it.
    open_card(&mut w);
    assert_eq!(card(&w)["type"], "pdf");
}

#[test]
fn remembering_keeps_the_choices_in_one_step_and_undo_gives_the_old_ones_back() {
    let dir = TempDir::new("pd-remember");
    let mut w = drawn_window(Some(dir.file("report.html")), [1280.0, 900.0]);
    open_card(&mut w);
    let before = steps(&w);
    click_on(&mut w, "processDocument.order.name");
    click_on(&mut w, "processDocument.blackAndWhite");
    save(&mut w);
    assert_eq!(steps(&w), before + 1);
    assert_eq!(w.state().session().history().unwrap().next_undo_label(), Some("Process Document Options"));
    let saved = w.state_mut().execute("process.document_options", &json!({})).unwrap()["saved"].clone();
    assert_eq!(saved, json!({"order": "name", "black_and_white": true}), "only what differs from the defaults is kept");
    open_card(&mut w);
    assert_eq!(card(&w)["order"], "name");
    assert_eq!(card(&w)["blackAndWhite"], true);
    let mid = steps(&w);
    save(&mut w);
    assert_eq!(steps(&w), mid, "the same choices again make no step");
    undo(&mut w);
    open_card(&mut w);
    assert_eq!(card(&w)["order"], "flow");
    assert_eq!(card(&w)["blackAndWhite"], false);
}

#[test]
fn save_with_nothing_changed_makes_no_step_and_without_the_tick_nothing_is_kept() {
    let dir = TempDir::new("pd-no-step");
    let mut w = drawn_window(Some(dir.file("report.html")), [1280.0, 900.0]);
    let before = steps(&w);
    open_card(&mut w);
    save(&mut w);
    assert_eq!(steps(&w), before, "the defaults are not kept");
    open_card(&mut w);
    click_on(&mut w, "processDocument.remember");
    click_on(&mut w, "processDocument.order.drawing");
    save(&mut w);
    assert_eq!(steps(&w), before, "the tick is off");
    assert_eq!(w.state_mut().execute("process.document_options", &json!({})).unwrap()["saved"], json!({}));
    open_card(&mut w);
    assert_eq!(card(&w)["order"], "flow", "the next card shows what the drawing keeps");
}

#[test]
fn escape_and_cancel_change_nothing_and_close_true_closes_the_card() {
    let dir = TempDir::new("pd-escape");
    let mut w = drawn_window(Some(dir.file("report.html")), [1280.0, 900.0]);
    let before = steps(&w);
    for leave in ["Escape", "Cancel", "close"] {
        open_card(&mut w);
        click_on(&mut w, "processDocument.order.name");
        match leave {
            "Escape" => key(&mut w, Key::Escape, Modifiers::NONE),
            "Cancel" => click_on(&mut w, "processDocument.cancel"),
            _ => run_command(&mut w, "window.processDocument", json!({"close": true})),
        }
        assert!(card(&w).is_null(), "{leave}");
        assert_eq!(steps(&w), before, "{leave}");
    }
    assert!(!dir.file("report.html").exists());
}

#[test]
fn another_drawing_closes_the_card() {
    let mut w = drawn_window(None, [1280.0, 900.0]);
    open_card(&mut w);
    run_command(&mut w, "file.new", json!({}));
    assert!(card(&w).is_null());
}

#[cfg(unix)]
#[test]
fn a_name_that_is_the_drawings_own_is_refused() {
    let dir = TempDir::new("pd-own");
    let own = dir.file("mine.diacraft");
    let link = dir.file("report.html");
    let mut w = drawn_window(Some(link.clone()), [1280.0, 900.0]);
    run_command(&mut w, "file.save_as", json!({"path": own}));
    std::os::unix::fs::symlink(&own, &link).unwrap();
    let before = std::fs::read(&own).unwrap();
    open_card(&mut w);
    save(&mut w);
    assert_eq!(std::fs::read(&own).unwrap(), before, "the drawing's file is as it was");
    let words = w.state().open_error().expect("a refusal is told").to_owned();
    assert!(words.contains("own file"), "{words}");
}

#[test]
fn a_name_without_a_type_gets_it_and_an_existing_file_is_asked_about() {
    let dir = TempDir::new("pd-ask");
    std::fs::write(dir.file("report.html"), "old").unwrap();
    let mut w = drawn_window(Some(dir.file("report")), [1280.0, 900.0]);
    open_card(&mut w);
    save(&mut w);
    assert!(w.state().element("replace.replace").is_some(), "the person is asked");
    assert_eq!(written(&dir.file("report.html")), "old");
    press(&mut w, "replace.replace");
    w.rest();
    assert!(written(&dir.file("report.html")).contains("Page-1"));
}

#[test]
fn a_name_of_another_type_is_refused_in_words() {
    let dir = TempDir::new("pd-type");
    let mut w = drawn_window(Some(dir.file("report.txt")), [1280.0, 900.0]);
    open_card(&mut w);
    save(&mut w);
    let words = w.state().open_error().expect("a refusal is told").to_owned();
    assert!(words.contains("report.txt") && words.contains(".html") && words.contains(".pdf") && words.contains(".docx"), "{words}");
    assert!(!dir.file("report.txt").exists());
}

#[test]
fn the_word_tile_opens_the_card_with_word_chosen_and_saves_a_word_document() {
    let dir = TempDir::new("pd-word");
    let target = dir.file("Orders.docx");
    let mut w = drawn_window(Some(target.clone()), [1280.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Process"}));
    assert!(usable(&w, "ribbon.Process.ExportToWord"));
    press(&mut w, "ribbon.Process.ExportToWord");
    w.rest();
    assert_eq!(card(&w)["type"], "docx");
    assert!(w.state().element("processDocument.type.docx").is_some());
    assert!(w.state().element("processDocument.paper.a4").is_some(), "a Word document is laid out on paper");
    save(&mut w);
    let bytes = std::fs::read(&target).unwrap();
    assert!(bytes.starts_with(b"PK"), "a package");
    assert_eq!(w.state().notice(), Some("Wrote Orders.docx: 2 elements on 2 pages."));
    // The type is the session's: the card opened by its own tile starts with it.
    open_card(&mut w);
    assert_eq!(card(&w)["type"], "docx");
}

#[test]
fn the_window_command_takes_the_type_it_is_given_and_refuses_an_unknown_one() {
    let mut w = drawn_window(None, [1280.0, 900.0]);
    run_command(&mut w, "window.processDocument", json!({"type": "pdf"}));
    assert_eq!(card(&w)["type"], "pdf");
    assert!(w.state_mut().execute("window.processDocument", &json!({"type": "xlsx"})).is_err());
}

#[test]
fn a_word_document_is_not_opened_after_it_is_written() {
    let dir = TempDir::new("pd-word-open");
    let target = dir.file("report.docx");
    let opened: Arc<Mutex<Vec<PathBuf>>> = Arc::default();
    let opener: FileOpener = {
        let opened = Arc::clone(&opened);
        Arc::new(move |path: &std::path::Path| {
            opened.lock().unwrap().push(path.to_path_buf());
            Ok(())
        })
    };
    let asked = Arc::new(Mutex::new(Vec::new()));
    let picker = picker(Some(target.clone()), &asked);
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_export_picker(picker).with_file_opener(opener));
    draw(&mut w);
    run_command(&mut w, "window.processDocument", json!({"type": "docx"}));
    assert!(w.state().element("processDocument.openWhenDone").is_none(), "the window opens web pages alone");
    assert!(card(&w)["openWhenDone"].is_null());
    save(&mut w);
    w.rest();
    assert!(target.exists());
    assert!(opened.lock().unwrap().is_empty());
}

#[test]
fn in_the_browser_the_word_tile_is_dim_and_says_why() {
    let _memory = Memory::on();
    let page = Page::new();
    let host: Arc<dyn FileHost> = Arc::clone(&page) as Arc<dyn FileHost>;
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_file_host(host));
    draw(&mut w);
    run_command(&mut w, "window.tab", json!({"tab": "Process"}));
    assert!(usable(&w, "ribbon.Process.ProcessDocument"));
    assert!(!usable(&w, "ribbon.Process.ExportToWord"));
    hover(&mut w, "ribbon.Process.ExportToWord");
    assert!(painted(&w, NO_WORD), "the reason is the tooltip of the tile");
    let refused = w.state_mut().execute("window.processDocument", &json!({"type": "docx"})).unwrap_err().to_string();
    assert!(refused.contains(NO_WORD), "{refused}");
    assert!(card(&w).is_null());
}

#[test]
fn an_export_after_a_cancelled_report_is_an_export() {
    let dir = TempDir::new("pd-cancel-dialog");
    let answers = Arc::new(Mutex::new(vec![Some(dir.file("page.png")), None]));
    let picker: ExportPicker = {
        let answers = Arc::clone(&answers);
        Arc::new(move |_| answers.lock().unwrap().pop().flatten())
    };
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_export_picker(picker));
    draw(&mut w);
    open_card(&mut w);
    save(&mut w);
    assert!(w.state().open_error().is_none(), "a cancelled dialog does nothing");
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    press(&mut w, "backstage.Export");
    crate::files::picture_export::accept_options(&mut w);
    assert!(std::fs::read(dir.file("page.png")).unwrap().starts_with(b"\x89PNG"), "the next name is an export's");
}

#[test]
fn open_when_done_opens_the_written_file() {
    let dir = TempDir::new("pd-open");
    let target = dir.file("report.html");
    let opened: Arc<Mutex<Vec<PathBuf>>> = Arc::default();
    let opener: FileOpener = {
        let opened = Arc::clone(&opened);
        Arc::new(move |path: &std::path::Path| {
            opened.lock().unwrap().push(path.to_path_buf());
            Ok(())
        })
    };
    let asked = Arc::new(Mutex::new(Vec::new()));
    let picker = picker(Some(target.clone()), &asked);
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_export_picker(picker).with_file_opener(opener));
    draw(&mut w);
    open_card(&mut w);
    assert_eq!(card(&w)["openWhenDone"], true, "on until the person takes it off");
    save(&mut w);
    let mut waited = 0;
    while opened.lock().unwrap().is_empty() && waited < 200 {
        std::thread::sleep(std::time::Duration::from_millis(10));
        w.step();
        waited += 1;
    }
    assert_eq!(opened.lock().unwrap().as_slice(), std::slice::from_ref(&target));
    open_card(&mut w);
    click_on(&mut w, "processDocument.openWhenDone");
    save(&mut w);
    w.rest();
    assert_eq!(opened.lock().unwrap().len(), 1, "the tick is off");
    open_card(&mut w);
    assert_eq!(card(&w)["openWhenDone"], false, "the choice stays for the session");
}

#[test]
fn in_the_browser_there_is_no_open_when_done_and_the_file_is_downloaded() {
    let _memory = Memory::on();
    let page = Page::new();
    let host: Arc<dyn FileHost> = Arc::clone(&page) as Arc<dyn FileHost>;
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_file_host(host));
    draw(&mut w);
    open_card(&mut w);
    assert!(w.state().element("processDocument.openWhenDone").is_none());
    press(&mut w, "processDocument.save");
    w.rest();
    assert!(w.state().name_card_open(), "the window asks for the name");
    press(&mut w, "name_card.save");
    w.rest();
    assert_eq!(page.delivered_names(), ["Drawing1.html"]);
    assert!(w.state().open_error().is_none());
}

#[test]
fn the_keyboard_walks_the_pages_and_space_ticks_and_enter_saves() {
    let dir = TempDir::new("pd-keys");
    let target = dir.file("keys.html");
    let mut w = drawn_window(Some(target.clone()), [1280.0, 900.0]);
    open_card(&mut w);
    click_on(&mut w, "processDocument.page.1");
    assert_eq!(ticks(&w), [false, true, false]);
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    key(&mut w, Key::Space, Modifiers::NONE);
    assert_eq!(ticks(&w), [false, false, false]);
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    key(&mut w, Key::Space, Modifiers::NONE);
    assert_eq!(ticks(&w), [false, false, true]);
    key(&mut w, Key::Enter, Modifiers::NONE);
    w.rest();
    assert!(card(&w).is_null(), "Enter saves");
    assert!(written(&target).contains("Sketch"));
}

#[test]
fn typing_a_title_and_a_subtitle_heads_the_report_and_is_kept() {
    let dir = TempDir::new("pd-title");
    let target = dir.file("t.html");
    let mut w = drawn_window(Some(target.clone()), [1280.0, 900.0]);
    open_card(&mut w);
    for (name, text) in [("title", "Intake manual"), ("subtitle", "Second draft")] {
        click_on(&mut w, &format!("processDocument.{name}"));
        key(&mut w, Key::A, ctrl());
        type_text(&mut w, text);
    }
    save(&mut w);
    let html = written(&target);
    assert!(html.contains("Intake manual") && html.contains("Second draft"));
    open_card(&mut w);
    assert_eq!(card(&w)["title"], "Intake manual");
    assert_eq!(card(&w)["subtitle"], "Second draft");
}

#[test]
fn every_control_is_named_and_labelled() {
    let mut w = drawn_window(None, [1280.0, 900.0]);
    open_card(&mut w);
    for label in ["Title", "Subtitle", "Activities", "Gateways", "Events", "Data", "Notes", "Shape Data", "Table of contents", "Landscape page"] {
        assert!(w.query_all_by_label(label).next().is_some(), "a screen reader finds {label}");
    }
    assert!(w.query_all_by_label("Pages chosen: 2 of 3").next().is_some(), "the number of pages chosen is said");
    let title = w.get_all_by_label("Title").find(|n| n.accesskit_node().role() == Role::TextInput);
    assert!(title.is_some(), "the box of the title has its label");
}

/// In a window too low for the card, the bar beside its body says that more lies below, with the pointer anywhere.
#[test]
fn a_low_window_draws_the_scroll_bar_of_the_card_and_a_tall_one_draws_none() {
    for (height, drawn) in [(480.0, true), (900.0, false)] {
        let mut w = drawn_window(None, [760.0, height]);
        open_card(&mut w);
        w.rest();
        let (title, save) = (element(&w, "processDocument.title"), element(&w, "processDocument.save"));
        let beside = Rect::from_x_y_ranges(title.max.x..=title.max.x + 20.0, title.min.y - 30.0..=save.min.y);
        assert_eq!(!scroll_bars(&w, beside).is_empty(), drawn, "{height} points high: {:?} in {beside:?}", scroll_bars(&w, beside));
    }
}

#[test]
fn in_a_narrow_window_nothing_is_cut_and_the_page_list_scrolls() {
    let size = [640.0, 420.0];
    let mut w = drawn_window(None, size);
    for n in 0..20 {
        run_command(&mut w, "page.add", json!({"name": format!("Extra page number {n}")}));
    }
    run_command(&mut w, "page.select", json!({"id": 1}));
    open_card(&mut w);
    let list = element(&w, "processDocument.page.list");
    assert!(list.min.x >= 0.0 && list.max.x <= size[0] && list.max.y <= size[1], "{list:?}");
    assert!(w.state().element("processDocument.page.23").is_none_or(|e| !list.intersects(e.rect)), "the last row waits below the list");
    for name in ["save", "cancel"] {
        let at = element(&w, &format!("processDocument.{name}"));
        assert!(at.max.x <= size[0] && at.max.y <= size[1] && at.min.y >= 0.0, "{name} stays in the window: {at:?}");
    }
    click_on(&mut w, "processDocument.page.1");
    for _ in 0..22 {
        key(&mut w, Key::ArrowDown, Modifiers::NONE);
    }
    let last = element(&w, "processDocument.page.23");
    let list = element(&w, "processDocument.page.list");
    assert!(last.min.y >= list.min.y - 0.5 && last.max.y <= list.max.y + 0.5, "{last:?} inside {list:?}");
}
