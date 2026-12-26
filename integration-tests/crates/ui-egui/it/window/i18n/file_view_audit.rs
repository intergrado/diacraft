//! The pages of the File view, the questions about a deleted or an unsaved drawing, the name card of Save As, the message of a file that does not open, Paste
//! Special's list of formats and the clipboard's cards in the pseudo language, the language that writes every text it looks up between `⟦` and `⟧`, so that a word
//! drawn without its marks was written outside the lookup. The names the engine's tables give for samples and paper sizes stay English, as do the names of file
//! types and of printers. Those of the templates and their categories are looked up.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::prefs::RecentStore;
use diacraft_i18n::{Catalogs, install};
use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::system_clipboard::PasteFormat;
use diacraft_ui_egui::{DiacraftApp, FileHost, PrintCancel, PrintJob, PrintService, PrinterInfo};
use egui::{Event, Key, Modifiers, Rect};
use serde_json::json;

use super::audit::{Audit, NARROW, WIDE, escape, judged, names_in, new_texts, painted, pseudo_window, right_click, words_of};
use crate::edit::clipboard::clipboard_shapes::{Host, Shared, blank, key_event, released, send, settle};
use crate::host::clipboard_external::{png, saved_drawing};
use crate::host::file_host::{Memory, Page};
use crate::host::system_bin::FolderBin;
use crate::support::{Rest, TempDir, Window, click, fast_window, move_to, press, run_command};

/// The width of the File view's rail, whose words are the commands' and another part's.
const RAIL: f32 = 92.0;

/// The system's printing, faked: two printers that take nothing.
struct Printers;

impl PrintService for Printers {
    fn printers(&self) -> Vec<PrinterInfo> {
        vec![
            PrinterInfo { name: "Office".to_owned(), label: "Office laser".to_owned(), default: true },
            PrinterInfo { name: "Plotter".to_owned(), label: String::new(), default: false },
        ]
    }

    fn submit(&self, _pdf: &[u8], _job: &PrintJob, _cancel: &PrintCancel) -> Result<String, String> {
        Err("this stand-in takes nothing".to_owned())
    }
}

/// A drawing of one page of 25.5 by 11 inches held upright on Letter, so that it takes three sheets and has a map of them.
fn three_sheets(dir: &TempDir) -> Session {
    let cells: String = [("PageScale", "1"), ("DrawingScale", "1"), ("PageWidth", "25.5"), ("PageHeight", "11"), ("PrintPageOrientation", "1")]
        .into_iter()
        .map(|(n, v)| format!(r#"<Cell N="{n}" V="{v}"/>"#))
        .collect();
    let file = dir.file("sheets.vsdx");
    std::fs::write(&file, VsdxBuilder::new().page(PageSpec::new(1, "Page-1").sheet(&cells)).build()).unwrap();
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": file.to_str().unwrap()})).unwrap();
    session
}

fn pseudo(w: &mut Window) {
    run_command(w, "window.displayLanguage", json!({"code": "pseudo"}));
}

/// The texts painted in the File view beside its rail: the title bar above it is another part's.
fn body_texts(w: &Window) -> Vec<String> {
    let top = rect_of(w, "backstage.back").top();
    words_of(painted(w).into_iter().filter(|(_, at)| at.x > RAIL && at.y >= top).collect())
}

/// Every word of `texts`, and of the notice in the status bar, is judged as seen `at`.
fn judge(audit: &mut Audit, w: &Window, at: &str) {
    audit.judge(&body_texts(w), at);
    if let Some(notice) = w.state().notice() {
        audit.judge(&[notice.to_owned()], &format!("notice, {at}"));
    }
}

/// The rect of the element called `name`, which is drawn.
fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// Opens the list of the element called `name`, judges what it shows that was not shown before, and closes it.
fn judge_list(w: &mut Window, audit: &mut Audit, name: &str) {
    let before = painted(w);
    let at = rect_of(w, name).center();
    click(w, at);
    w.rest();
    let shown = new_texts(w, &before);
    assert!(!shown.is_empty(), "{name} opened nothing");
    audit.judge(&shown, name);
    escape(w);
    w.rest();
}

/// Rests the pointer on the element called `name` and judges what it shows.
fn judge_tip(w: &mut Window, audit: &mut Audit, name: &str) {
    let before = painted(w);
    let at = rect_of(w, name).center();
    move_to(w, at);
    for _ in 0..8 {
        w.step();
    }
    audit.judge(&new_texts(w, &before), &format!("tip of {name}"));
    let far = w.ctx.content_rect().right_bottom() - egui::vec2(2.0, 2.0);
    move_to(w, far);
    w.step();
}

/// The controls named from `prefix` lie inside the window and none lies over another.
fn inside_and_apart(w: &Window, prefix: &str) {
    let screen = w.ctx.content_rect();
    let found: Vec<(String, Rect)> = w.state().elements().iter().filter(|e| e.name.starts_with(prefix)).map(|e| (e.name.clone(), e.rect)).collect();
    assert!(!found.is_empty(), "no control named {prefix}");
    for (name, rect) in &found {
        assert!(screen.contains_rect(*rect), "{name} at {rect:?} is outside {screen:?}");
        for (other, at) in &found {
            let over = rect.intersect(*at);
            assert!(name == other || over.width() <= 0.5 || over.height() <= 0.5, "{name} lies over {other}: {over:?}");
        }
    }
}

fn print_window(session: Session, service: bool, size: [f32; 2]) -> Window {
    let mut app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
    if service {
        app = app.with_print_service(Arc::new(Printers));
    }
    let mut w = fast_window(app, size);
    w.rest();
    pseudo(&mut w);
    run_command(&mut w, "window.backstage", json!({"page": "Print"}));
    w.rest();
    w
}

/// Exempt: the names of the printers and of the fields the drawing's own text may hold.
fn print_audit() -> Audit {
    let mut audit = Audit::new();
    audit.exempt.extend(["Office laser", "Plotter", "Office", "Page-1", "PDF"].map(str::to_owned));
    audit
}

#[test]
fn the_print_page_draws_no_word_outside_the_lookup() {
    let dir = TempDir::new("i18n-print");
    let mut audit = print_audit();
    let mut w = print_window(three_sheets(&dir), true, [1280.0, 900.0]);
    judge(&mut audit, &w, "the Print page");
    // Each range with its summary, the preview and the bar under it.
    for range in ["all", "current", "view", "custom"] {
        run_command(&mut w, "print.set", json!({"pages": range}));
        w.rest();
        judge(&mut audit, &w, range);
    }
    // Collation is for several copies.
    run_command(&mut w, "print.set", json!({"copies": 2}));
    w.rest();
    for list in ["print.printer", "print.collate", "print.duplex"] {
        judge_list(&mut w, &mut audit, list);
    }
    // Print Selection with nothing selected is quiet, and its tip says why.
    judge_tip(&mut w, &mut audit, "print.pages.selection");
    for tip in ["print.pages.all", "print.zoomOut", "print.fit", "print.next", "print.copies.up", "print.start", "print.map.1"] {
        judge_tip(&mut w, &mut audit, tip);
    }
    // Save as PDF, in black and white.
    run_command(&mut w, "print.set", json!({"printer": "pdf", "color": "grayscale"}));
    w.rest();
    judge(&mut audit, &w, "Save as PDF");
    // The header and footer, and the menu of the fields.
    run_command(&mut w, "window.headerFooter", json!({}));
    w.rest();
    judge(&mut audit, &w, "Edit Header & Footer");
    judge_list(&mut w, &mut audit, "print.headerFooter.field.header_left");
    judge_tip(&mut w, &mut audit, "print.headerFooter.font_points");
    // A size in points is a number and a unit symbol.
    audit.found.retain(|word, _| !word.ends_with(" pt"));
    judged(audit);
}

#[test]
fn the_print_page_with_no_printing_says_so_in_the_lookup() {
    let dir = TempDir::new("i18n-print-none");
    let mut audit = print_audit();
    let w = print_window(three_sheets(&dir), false, [1280.0, 900.0]);
    judge(&mut audit, &w, "no printing service");
    judged(audit);
}

#[test]
fn the_header_and_footer_dialog_stays_inside_a_narrow_window_in_the_pseudo_language() {
    let dir = TempDir::new("i18n-print-narrow");
    let mut w = print_window(three_sheets(&dir), true, NARROW);
    run_command(&mut w, "window.headerFooter", json!({}));
    w.rest();
    inside_and_apart(&w, "print.headerFooter.");
}

/// The names the engine gives its samples, which the New page shows as they are.
fn sample_names() -> BTreeSet<String> {
    let mut session = Session::new();
    let mut names = BTreeSet::new();
    let samples = session.execute("sample.list", &json!({})).unwrap();
    names_in(&samples, &mut names);
    for sample in samples["samples"].as_array().into_iter().flatten() {
        names.extend(sample["description"].as_str().map(str::to_owned));
    }
    names
}

fn new_page(size: [f32; 2]) -> Window {
    let mut w = pseudo_window(size);
    run_command(&mut w, "window.backstage", json!({"page": "New"}));
    w.rest();
    w
}

#[test]
fn the_new_page_draws_no_word_outside_the_lookup() {
    let mut audit = Audit::new();
    audit.exempt.extend(sample_names());
    let mut w = new_page(WIDE);
    judge(&mut audit, &w, "Featured");
    // A tile's name and category may be cut with an ellipsis, which the audit lets through as the start of a name.
    for heading in ["backstage.heading.Templates", "backstage.heading.Personal", "backstage.heading.Sample Diagrams"] {
        press(&mut w, heading);
        w.rest();
        judge(&mut audit, &w, heading);
    }
    press(&mut w, "backstage.tile.sample.order_process");
    w.rest();
    judge(&mut audit, &w, "a sample's pane");
    run_command(&mut w, "window.templateDetail", json!({"template": "cross_functional_flowchart"}));
    w.rest();
    judge(&mut audit, &w, "a template's detail");
    judge_tip(&mut w, &mut audit, "backstage.detail.create");
    // A search that finds nothing.
    run_command(&mut w, "window.templateDetail", json!({"close": true}));
    press(&mut w, "backstage.heading.Featured");
    w.rest();
    press(&mut w, "backstage.template.search");
    w.input_mut().events.push(Event::Text("qqqqqq".to_owned()));
    w.rest();
    // What was typed stands in the box.
    audit.exempt.insert("qqqqqq".to_owned());
    judge(&mut audit, &w, "a search that finds nothing");
    judge_tip(&mut w, &mut audit, "backstage.template.search_button");
    judged(audit);
}

/// A window with a bin that does what `bin` does, in the pseudo language.
fn bin_window(bin: Arc<FolderBin>, size: [f32; 2]) -> Window {
    let app = DiacraftApp::new(Session::new(), None).with_system_bin(bin);
    let mut w = fast_window(app, size);
    w.rest();
    pseudo(&mut w);
    w.rest();
    w
}

/// Asks to delete `name`, a file of `dir`, and judges the card on view. → the texts painted before the card was.
fn ask_about(w: &mut Window, audit: &mut Audit, dir: &TempDir, name: &str, at: &str) -> Vec<(String, egui::Pos2)> {
    let file = dir.file(name);
    std::fs::write(&file, b"a drawing").unwrap();
    let before = painted(w);
    assert!(w.state_mut().ask_to_bin(&file), "{at}");
    w.rest();
    audit.judge(&new_texts(w, &before), at);
    before
}

/// Judges what the last Delete file said.
fn judge_outcome(w: &Window, audit: &mut Audit, at: &str) {
    let words = w.state().bin_outcome().unwrap_or_else(|| panic!("{at}: nothing said")).words().to_owned();
    audit.judge(&[words], at);
}

#[test]
fn the_questions_about_a_deleted_drawing_draw_no_word_outside_the_lookup() {
    let dir = TempDir::new("i18n-bin");
    let mut audit = Audit::new();
    // The bin takes the file.
    let mut w = bin_window(FolderBin::new(dir.file("bin")), [1000.0, 700.0]);
    ask_about(&mut w, &mut audit, &dir, "one.vsdx", "the first question");
    inside_and_apart(&w, "bin.");
    press(&mut w, "bin.move");
    w.rest();
    judge_outcome(&w, &mut audit, "moved");
    // It refuses.
    let mut w = bin_window(FolderBin::refusing(dir.file("refusing"), "it is read only"), [1000.0, 700.0]);
    ask_about(&mut w, &mut audit, &dir, "two.vsdx", "the question before a refusal");
    press(&mut w, "bin.move");
    w.rest();
    judge_outcome(&w, &mut audit, "refused");
    // It cannot take it: the second question, at the narrow size.
    let mut w = bin_window(FolderBin::without_bin(dir.file("none"), "it is on a network path", None), NARROW);
    let before = ask_about(&mut w, &mut audit, &dir, "three.vsdx", "the question before the second");
    press(&mut w, "bin.move");
    w.rest();
    audit.judge(&new_texts(&w, &before), "delete it permanently?");
    inside_and_apart(&w, "bin.");
    press(&mut w, "bin.delete");
    w.rest();
    judge_outcome(&w, &mut audit, "deleted permanently");
    // It does not show the file, and keeps a copy.
    let mut w = bin_window(FolderBin::losing(dir.file("losing"), dir.file("copies"), None), [1000.0, 700.0]);
    let before = ask_about(&mut w, &mut audit, &dir, "four.vsdx", "the question before the copy");
    press(&mut w, "bin.move");
    w.rest();
    audit.judge(&new_texts(&w, &before), "delete the copy?");
    judge_outcome(&w, &mut audit, "kept");
    press(&mut w, "bin.copy.delete");
    w.rest();
    judge_outcome(&w, &mut audit, "the copy deleted");
    // A window with no bin.
    let mut w = fast_window(DiacraftApp::new(Session::new(), None), [1000.0, 700.0]);
    w.rest();
    pseudo(&mut w);
    let file = dir.file("five.vsdx");
    std::fs::write(&file, b"a drawing").unwrap();
    assert!(!w.state_mut().ask_to_bin(&file));
    w.rest();
    judge_outcome(&w, &mut audit, "no bin");
    judged(audit);
}

/// A window on a clipboard of the test's own, in the pseudo language.
fn clipboard_window(desk: &Shared) -> Window {
    let app = DiacraftApp::new(blank(), None).with_inline_pictures(bundled_drawer()).with_system_clipboard(Box::new(Host(1, Arc::clone(desk))));
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    pseudo(&mut w);
    w
}

#[test]
fn paste_special_draws_no_word_outside_the_lookup() {
    let desk = Shared::default();
    let mut w = clipboard_window(&desk);
    let picture = png(96, 48);
    desk.lock().unwrap().other_program_puts(&[
        ("image/svg+xml", br#"<svg xmlns="http://www.w3.org/2000/svg" width="9" height="9"/>"#),
        ("image/png", &picture),
        ("text/html", b"<p>a</p>"),
        ("text/rtf", b"{\\rtf1 a}"),
        ("text/plain;charset=utf-8", b"Alpha"),
        ("text/uri-list", b"file:///tmp/a.txt\n"),
    ]);
    let chord = Modifiers { alt: true, ctrl: false, shift: false, mac_cmd: false, command: true };
    send(&mut w, key_event(Key::V, chord, false));
    send(&mut w, released(Key::V, chord));
    settle(&mut w);
    // Only the names and explanations of the formats are this part's words: the dialog's own are another's.
    let table: BTreeSet<&str> = PasteFormat::ALL.iter().flat_map(|f| [f.name(), f.result()]).collect();
    let mut audit = Audit::new();
    let listed: Vec<String> = w.state().elements().iter().filter_map(|e| e.name.strip_prefix("paste_special.as.").map(str::to_owned)).collect();
    assert!(listed.len() >= 5, "the dialog lists the formats: {listed:?}");
    for id in listed {
        press(&mut w, &format!("paste_special.as.{id}"));
        settle(&mut w);
        audit.judge(&words_of(painted(&w)), &format!("Paste Special, {id}"));
    }
    audit.found.retain(|word, _| table.contains(word.as_str()));
    judged(audit);
}

/// The question of a pasted drawing and the question before Convert to Group breaks a link.
#[test]
fn the_clipboards_cards_draw_no_word_outside_the_lookup() {
    let mut audit = Audit::new();
    // A pasted list of files that holds a drawing alone.
    let path = saved_drawing("i18n-cards");
    let desk = Shared::default();
    let mut w = clipboard_window(&desk);
    desk.lock().unwrap().other_program_puts(&[("text/uri-list", format!("file://{}\n", path.display()).as_bytes())]);
    let before = painted(&w);
    crate::edit::clipboard::clipboard_shapes::paste(&mut w);
    audit.exempt.insert(path.file_name().unwrap().to_string_lossy().into_owned());
    assert!(w.state().element("paste_drawing.open").is_some(), "the card offers the drawing");
    audit.judge(&new_texts(&w, &before), "a pasted drawing");
    std::fs::remove_file(&path).unwrap();
    // Convert to Group of a shape from a stencil asks first. The shapes of the window's drawing are selected.
    let mut w = pseudo_window(WIDE);
    press(&mut w, "ribbon.Home.ObjectsGroupMenu");
    w.rest();
    let before = painted(&w);
    press(&mut w, "menu.ObjectsConvertToGroup");
    w.rest();
    assert!(w.state().element("breakmaster.ok").is_some(), "the question is asked");
    audit.judge(&new_texts(&w, &before), "Convert to Group");
    inside_and_apart(&w, "breakmaster.");
    judged(audit);
}

/// A catalog's sentence with a place in it takes the file's and the bin's names.
#[test]
fn a_sentence_with_a_name_keeps_it_in_another_language() {
    let dir = TempDir::new("i18n-bin-de");
    let rows = "\tMove {name} to the {bin}?\t{name} nach {bin} verschieben?\n\t{name} was moved to the {bin}.\t{name} liegt jetzt in {bin}.\n";
    install(Catalogs::from_owned("de", rows));
    let app = DiacraftApp::new(Session::new(), None).with_system_bin(FolderBin::new(dir.file("bin")));
    let mut w = fast_window(app, [1000.0, 700.0]);
    w.rest();
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    let file = dir.file("Plan.vsdx");
    std::fs::write(&file, b"a drawing").unwrap();
    assert!(w.state_mut().ask_to_bin(&file));
    w.rest();
    let painted = words_of(painted(&w));
    assert!(painted.iter().any(|t| t == "Plan.vsdx nach Test Bin verschieben?"), "{painted:?}");
    press(&mut w, "bin.move");
    w.rest();
    assert_eq!(w.state().bin_outcome().map(|o| o.words().to_owned()), Some("Plan.vsdx liegt jetzt in Test Bin.".to_owned()));
}

/// Exempt: what a person or a test gave, names of files and folders, which stay as they are.
fn drop_data(audit: &mut Audit, data: &[&str]) {
    audit.found.retain(|word, _| !data.contains(&word.as_str()));
}

/// A window on a list of recent drawings that holds two of the test's files, the first a favourite, in the pseudo language.
fn recent_window(dir: &TempDir) -> Window {
    let mut recent = RecentStore::in_memory();
    for name in ["plan.vsdx", "site.odg"] {
        let path = dir.file(name);
        std::fs::write(&path, b"a drawing").unwrap();
        recent.add(&path).unwrap();
    }
    recent.set_favorite(dir.file("plan.vsdx").to_str().unwrap(), true).unwrap();
    let app = DiacraftApp::new(Session::new(), None).with_recent(recent);
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    pseudo(&mut w);
    w
}

#[test]
fn the_home_and_open_pages_draw_no_word_outside_the_lookup() {
    let dir = TempDir::new("i18n-recent");
    let mut audit = Audit::new();
    let mut w = recent_window(&dir);
    for page in ["Home", "Open"] {
        run_command(&mut w, "window.backstage", json!({"page": page}));
        w.rest();
        judge(&mut audit, &w, page);
    }
    // The menu of a row, and the question of Clear non-favorite items.
    let at = rect_of(&w, "open.favorites.row.0").center();
    let before = painted(&w);
    right_click(&mut w, at);
    let menu = new_texts(&w, &before);
    assert!(menu.len() >= 5, "the menu's rows: {menu:?}");
    audit.judge(&menu, "the menu of a recent row");
    press(&mut w, "recent.menu.clear");
    w.rest();
    audit.judge(&new_texts(&w, &before), "clear the recent drawings?");
    inside_and_apart(&w, "recent.clear.");
    press(&mut w, "recent.clear.clear");
    w.rest();
    judge(&mut audit, &w, "what Clear said");
    drop_data(&mut audit, &[dir.path().to_str().unwrap(), "plan.vsdx", "site.odg"]);
    judged(audit);
}

#[test]
fn the_info_page_and_custom_properties_draw_no_word_outside_the_lookup() {
    let mut audit = Audit::new();
    let mut w = pseudo_window(WIDE);
    run_command(&mut w, "document.set_properties", json!({"custom": [{"name": "Zz", "type": "text", "value": "Qq"}]}));
    run_command(&mut w, "window.backstage", json!({"page": "Info"}));
    w.rest();
    judge(&mut audit, &w, "the Info page");
    let before = painted(&w);
    press(&mut w, "doc-properties.custom");
    w.rest();
    let shown = new_texts(&w, &before);
    assert!(shown.len() >= 4, "the dialog: {shown:?}");
    audit.judge(&shown, "Custom Properties");
    // The title that the drawing holds is its data, as the property and the value of the test are.
    drop_data(&mut audit, &["Zz", "Qq", "Untitled"]);
    judged(audit);
}

#[test]
fn the_question_of_an_unsaved_drawing_draws_no_word_outside_the_lookup() {
    let mut audit = Audit::new();
    let mut w = pseudo_window(NARROW);
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    w.rest();
    let before = painted(&w);
    press(&mut w, "backstage.Close");
    w.rest();
    assert!(w.state().element("prompt.save").is_some(), "the drawing has changes that are not saved");
    audit.judge(&new_texts(&w, &before), "the question of an unsaved drawing");
    inside_and_apart(&w, "prompt.");
    judged(audit);
}

/// A window whose files go through a host of the test's own, which has no dialog of its own to name a file, so the window's card asks.
fn card_window(page: &Arc<Page>) -> Window {
    let host: Arc<dyn FileHost> = Arc::clone(page) as Arc<dyn FileHost>;
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer()).with_file_host(host);
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    w
}

/// Opens the card that the rail's entry `entry` asks a name with. → the texts painted before the card was.
fn open_card(w: &mut Window, entry: &str) -> Vec<(String, egui::Pos2)> {
    run_command(w, "window.backstage", json!({"page": "Home"}));
    w.rest();
    let before = painted(w);
    press(w, &format!("backstage.{entry}"));
    w.rest();
    assert!(w.state().element("name_card.save").is_some(), "{entry} asks a name");
    before
}

/// The words painted in the kind's row of the name card, one for each kind, by the extension.
fn kind_rows(w: &Window) -> Vec<(String, String)> {
    let painted = painted(w);
    w.state()
        .elements()
        .iter()
        .filter_map(|e| Some((e.name.strip_prefix("name_card.kind.")?.to_owned(), e.rect)))
        .map(|(extension, rect)| {
            let words = painted.iter().filter(|(_, at)| rect.expand(1.0).contains(*at)).map(|(text, _)| text.as_str()).collect::<String>();
            (extension, words)
        })
        .collect()
}

#[test]
fn the_name_cards_of_save_as_and_export_draw_no_word_outside_the_lookup() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut audit = Audit::new();
    let mut w = card_window(&page);
    pseudo(&mut w);
    for entry in ["Save As", "Export"] {
        let before = open_card(&mut w, entry);
        let card = new_texts(&w, &before);
        assert!(card.len() >= 5, "{entry}: the heading, the words, the types and the buttons: {card:?}");
        audit.judge(&card, entry);
        inside_and_apart(&w, "name_card.save");
        press(&mut w, "name_card.cancel");
        w.rest();
    }
    // The name of the file is data.
    audit.found.retain(|word, _| !word.starts_with("Drawing1."));
    judged(audit);
}

#[test]
fn the_file_types_of_save_as_are_the_same_in_english() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = card_window(&page);
    open_card(&mut w, "Save As");
    let labels = [
        ("diacraft", "DiaCraft drawing (.diacraft)"),
        ("diacraft-template", "DiaCraft template (.diacraft-template)"),
        ("odg", "OpenDocument drawing (.odg)"),
        ("otg", "OpenDocument drawing template (.otg)"),
        ("drawio", "draw.io diagram (.drawio)"),
        ("drawio.svg", "draw.io SVG (.drawio.svg)"),
        ("drawio.png", "draw.io PNG (.drawio.png)"),
        ("bpmn", "BPMN process model (.bpmn)"),
        ("excalidraw", "Excalidraw scene (.excalidraw)"),
        ("vsdx", "Visio Drawing (.vsdx)"),
        ("vsdm", "Visio Macro-Enabled Drawing (.vsdm)"),
        ("vssx", "Visio Stencil (.vssx)"),
        ("vssm", "Visio Macro-Enabled Stencil (.vssm)"),
        ("vstx", "Visio Template (.vstx)"),
        ("vstm", "Visio Macro-Enabled Template (.vstm)"),
    ];
    let rows = kind_rows(&w);
    assert!(rows.len() >= 10, "the kinds of a drawing: {rows:?}");
    for (extension, words) in &rows {
        let expected = labels.iter().find(|(e, _)| e == extension).map(|(_, label)| *label);
        assert_eq!(Some(words.as_str()), expected, "{extension}");
    }
}

#[test]
fn a_type_of_file_keeps_the_name_of_its_program_in_another_language() {
    let _memory = Memory::on();
    install(Catalogs::from_owned("de", "\t{app} Drawing (.vsdx)\t{app}-Zeichnung (.vsdx)\n"));
    let page = Page::new();
    let mut w = card_window(&page);
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    open_card(&mut w, "Save As");
    let rows = kind_rows(&w);
    let (_, words) = rows.iter().find(|(extension, _)| extension == "vsdx").expect("the drawing's type is offered");
    assert!(words.ends_with("-Zeichnung (.vsdx)") && !words.contains('{'), "{words:?}");
}

#[test]
fn the_message_of_a_file_that_does_not_open_draws_no_word_outside_the_lookup() {
    let dir = TempDir::new("i18n-broken");
    let path = dir.file("broken.vsdx");
    std::fs::write(&path, b"not a drawing at all").unwrap();
    let mut audit = Audit::new();
    let mut w = pseudo_window(WIDE);
    let before = painted(&w);
    let ctx = w.ctx.clone();
    w.state_mut().open_path(&ctx, path);
    w.rest();
    assert!(w.state().open_error().is_some(), "the file is refused");
    audit.judge(&new_texts(&w, &before), "a file that does not open");
    drop_data(&mut audit, &["broken.vsdx"]);
    judged(audit);
}
