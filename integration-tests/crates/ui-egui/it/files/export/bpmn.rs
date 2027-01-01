//! Saving and exporting a process model from the window: the kinds, the Export Process Model card with its pages and ticks, the
//! card of notes and the closing question. The engine's reading of a drawing's elements is stood in for where a write is meant to work: a shape whose words begin with `task` is a
//! Task, any other shape with words is no BPMN shape, and a shape with no words says nothing. Dialogs are the test's own.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

use diacraft_bpmn::write::model::{
    Bounds, Common, Diagram, File, Key as Ident, Look, Node, NodeKind, Page, Plane, Process, Repeats, Scope, Shape, Task, Text, Work,
};
use diacraft_doc::{Document, ShapeType, TextPart};
use diacraft_engine::bpmnfile::write::seams::with_elements;
use diacraft_engine::bpmnfile::written::{Class, Told};
use diacraft_engine::memfs::{self, Keep};
use diacraft_ui_egui::{Delivered, DroppedFile, FileHost, Want, place};
use egui::accesskit::Toggled;
use egui::{Context, Key, Modifiers, ViewportEvent, ViewportId};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::json;

use crate::edit::text::editing::{edit_window_with, key};
use crate::files::drawio_save_ui::{Asked, extensions, last, open_with_the_dialog, save, save_as, window_with as dialog_window};
use crate::files::saving::ctrl;
use crate::files::web_page_export::{start_export, window_with};
use crate::support::{Rest, TempDir, Window, press, run_command};

/// The first sentence of every summary.
const FIRST: &str = "The file holds the BPMN shapes and flows of the drawing with their places, names, colors and shape data. Fonts, line styles, effects, themes, layers, comments and \
                     links are not in it.";

/// The engine's words for a drawing, or the pages chosen, without one element.
const NO_ELEMENT: &str = "holds no BPMN shape";

/// The words of a greyed simulation tick.
const NO_SCENARIO: &str = "This drawing has no simulation scenario.";

/// The label of the kind.
const LABEL: &str = "BPMN process model (.bpmn)";

// ------------------------------------------------------------------------------------------------------------------------------------------------ the browser's way

/// The browser's way: the window's own card names the file, and what is delivered is kept.
#[derive(Default)]
struct Browser {
    delivered: Mutex<Vec<(String, Vec<u8>)>>,
    picks: Mutex<VecDeque<String>>,
}

/// Memory files for this thread while a test runs, and nothing left in the store after it.
struct Memory;

impl Memory {
    fn on() -> Memory {
        memfs::use_on_this_thread(true);
        memfs::clear();
        Memory
    }
}

impl FileHost for Browser {
    fn choose(&self, ctx: &Context, _want: Want) -> Receiver<Option<PathBuf>> {
        let (tx, rx) = channel();
        let answer = self.picks.lock().unwrap().pop_front().map(|name| {
            let path = place(&name);
            memfs::put(&path, Vec::new(), Keep::Once).unwrap();
            path
        });
        tx.send(answer).unwrap();
        ctx.request_repaint();
        rx
    }

    fn deliver(&self, ctx: &Context, path: &Path) -> Receiver<Result<Delivered, String>> {
        let (tx, rx) = channel();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let answer = match memfs::take(path) {
            Some(bytes) => {
                self.delivered.lock().unwrap().push((name, bytes));
                Ok(Delivered::Downloaded)
            }
            None => Err("there was nothing to hand over.".to_owned()),
        };
        tx.send(answer).unwrap();
        ctx.request_repaint();
        rx
    }

    fn dropped(&self) -> Vec<DroppedFile> {
        Vec::new()
    }

    fn refusals(&self) -> Vec<String> {
        Vec::new()
    }

    fn release(&self, path: &Path) {
        memfs::remove(path);
    }
}

impl Drop for Memory {
    fn drop(&mut self) {
        memfs::use_on_this_thread(false);
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the elements of a drawing

fn text(value: &str) -> Text {
    Text::from(value)
}

fn common(key: Ident, name: &str) -> Common {
    Common { key, name: text(name), documentation: text(""), categories: Vec::new(), rows: Vec::new(), settings: Arc::default() }
}

fn words_of(shape: &diacraft_doc::Shape) -> String {
    let parts = shape.text.as_ref().map(|text| text.parts.as_slice()).unwrap_or_default();
    parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(chars.as_ref()) } else { None }).collect()
}

fn task(page: u32, shape: u32, name: &str) -> Node {
    let work = Work::Task { task: Task::Plain, script: text("") };
    Node {
        common: common(Ident::Shape { page, shape }, name),
        kind: NodeKind::Activity { work, repeats: Repeats::No, is_compensation: false },
        roles: Vec::new(),
        default: None,
        inputs: Vec::new(),
        outputs: Vec::new(),
    }
}

fn page_of(page: u32, name: &str, nodes: Vec<Node>) -> Page {
    let shapes = nodes
        .iter()
        .enumerate()
        .map(|(at, node)| {
            let x = 100.0 * f64::from(u32::try_from(at).unwrap() + 1);
            let bounds = Bounds { x, y: 100.0, width: 80.0, height: 60.0 };
            Shape { of: node.common.key, bounds, is_horizontal: None, is_expanded: None, has_marker: None, label: None, look: Look::default() }
        })
        .collect();
    let process = Process {
        common: common(Ident::PageProcess(page), name),
        is_public: None,
        content: Scope { nodes, ..Scope::default() },
        page_rows: Vec::new(),
    };
    let diagram = Diagram {
        name: text(name),
        documentation: text(""),
        resolution: 96.0,
        page: Bounds { x: 0.0, y: 0.0, width: 816.0, height: 1056.0 },
        shapes,
        edges: Vec::new(),
    };
    Page { page, plane: Plane::Process, collaboration: None, processes: vec![process], diagram, settings: Arc::default() }
}

/// The stand-in of the reading of the drawing's elements.
fn stand_in(doc: &Document, asked: &[u32], told: &mut Told) -> File {
    let mut pages = Vec::new();
    for page in asked.iter().filter_map(|id| doc.page(*id)) {
        let mut nodes = Vec::new();
        for shape in page.shapes.iter().filter(|shape| !shape.del && shape.kind != ShapeType::Guide) {
            let words = words_of(shape);
            if words.starts_with("task") {
                nodes.push(task(page.id, shape.id, &words));
            } else if !words.is_empty() {
                told.add(Class::ShapesLeftOut, &words);
            }
        }
        if !nodes.is_empty() {
            pages.push(page_of(page.id, &page.name, nodes));
        }
    }
    File {
        name: text(""),
        version: text("0.3.1"),
        namespace: None,
        kept: Vec::new(),
        resources: Vec::new(),
        messages: Vec::new(),
        pages,
        settings: Arc::default(),
        roots: Vec::new(),
    }
}

/// Runs `run` with the stand-in in the place of the reading. The window's work must run on this thread: a window with a host for files does, and a save does.
fn standing<T>(run: impl FnOnce() -> T) -> T {
    with_elements(stand_in, run)
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the drawings

/// Draws a rectangle of the words `words` on the page `page`.
fn rectangle(w: &mut Window, page: u32, x: f64, words: &str) {
    let made = w.state_mut().execute("shape.draw", &json!({"page": page, "tool": "rectangle", "points": [[x, 1.0], [x + 1.0, 1.5]]})).unwrap();
    let id = made["id"].as_u64().unwrap();
    w.state_mut().execute("shape.set_text", &json!({"page": page, "id": id, "text": words})).unwrap();
    w.rest();
}

/// The ids of the pages, in the order of the tabs.
fn page_ids(w: &Window) -> Vec<u32> {
    w.state().session().document().unwrap().pages.iter().map(|page| page.id).collect()
}

/// A window in the browser on a drawing with a task on its first page.
fn browser_window(browser: &Arc<Browser>) -> Window {
    let host: Arc<dyn FileHost> = Arc::clone(browser) as Arc<dyn FileHost>;
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_file_host(host));
    let first = page_ids(&w)[0];
    rectangle(&mut w, first, 1.0, "task A");
    w
}

/// Export, the kind chosen on the window's card, and Save: the card of the process model is on the screen.
fn ask_in_the_browser(w: &mut Window) {
    let ctx = w.ctx.clone();
    w.state_mut().export_dialog(&ctx);
    w.rest();
    press(w, "name_card.kind.bpmn");
    press(w, "name_card.save");
    w.rest();
}

/// The card of a process model of the desktop's Export, asked for a drawing of three pages.
pub(crate) fn desktop_card(dir: &TempDir) -> (Window, PathBuf) {
    let target = dir.file("plan.bpmn");
    let mut w = window_with(target.clone(), None);
    start_export(&mut w);
    (w, target)
}

/// Whether the control labelled `label` is ticked.
fn ticked(w: &Window, label: &str) -> bool {
    w.get_by_label(label).accesskit_node().toggled() == Some(Toggled::True)
}

/// The name and the description of what has the keyboard.
fn focused(w: &Window) -> Option<(String, Option<String>)> {
    let node = w.query_all(By::new().predicate(|node| node.is_focused())).next()?;
    let node = node.accesskit_node();
    Some((node.label().unwrap_or_default(), node.description()))
}

/// Replaces what a box of the card holds.
fn type_into(w: &mut Window, name: &str, text: &str) {
    press(w, name);
    key(w, Key::A, ctrl());
    w.input_mut().events.push(egui::Event::Text(text.to_owned()));
    w.rest();
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the card

/// The name of a `.bpmn` file opens the card, nothing is written before OK, OK writes the model and hands it over, and the card of notes says the first sentence.
#[test]
fn the_name_of_a_process_model_opens_the_card_and_ok_writes_it_and_says_what_it_does_not_hold() {
    let _memory = Memory::on();
    let browser = Arc::new(Browser::default());
    let mut w = browser_window(&browser);
    ask_in_the_browser(&mut w);
    for name in ["bpmn.pages.all", "bpmn.pages.range", "bpmn.from", "bpmn.to", "bpmn.details", "bpmn.ok", "bpmn.cancel"] {
        assert!(w.state().element(name).is_some_and(|e| e.enabled), "{name}");
    }
    // Current page is greyed when the page holds no BPMN shape, which the query of the page's process answers.
    assert!(w.state().element("bpmn.pages.current").is_some(), "Current page");
    assert!(w.query_by_label("Export Process Model").is_some(), "the card has its title");
    assert!(w.state().element("bpmn.simulation").is_some_and(|e| !e.enabled), "no scenario, so the tick is greyed");
    assert!(w.state().is_modal_open(), "nothing under the card takes the keys");
    assert!(browser.delivered.lock().unwrap().is_empty(), "nothing is written before OK");
    standing(|| {
        press(&mut w, "bpmn.ok");
        w.rest();
    });
    let delivered = browser.delivered.lock().unwrap().clone();
    let (name, bytes) = delivered.first().expect("the model is handed over");
    let model = String::from_utf8(bytes.clone()).unwrap();
    assert!(name.ends_with(".bpmn") && model.contains("<bpmn:definitions") && model.contains("name=\"task A\""), "{name}: {model}");
    assert_eq!(w.state().save_note().and_then(|parts| parts.first()).map(String::as_str), Some(FIRST));
    assert!(w.state().element("bpmn.ok").is_none(), "the card is gone");
    assert!(w.state().session().path().is_none(), "an export is no save");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Tab reaches the pages, From, To and the ticks in that order, each says its label, and the greyed tick reads its reason.
#[test]
fn tab_goes_through_the_card_in_reading_order_and_the_greyed_tick_reads_its_reason() {
    let dir = TempDir::new("bpmn-tab");
    let (mut w, _) = desktop_card(&dir);
    let wanted = ["All pages with BPMN shapes", "From", "From page", "To page", "Include shape data", "OK", "Cancel"];
    let mut reached = Vec::new();
    for _ in 0..16 {
        key(&mut w, Key::Tab, Modifiers::NONE);
        if let Some((label, _)) = focused(&w) {
            reached.push(label);
        }
    }
    // Tab goes round: the order is read from the first choice on.
    let first = reached.iter().position(|label| label == wanted[0]).unwrap_or_else(|| panic!("{reached:?}"));
    let order: Vec<&str> = reached.iter().skip(first).map(String::as_str).filter(|label| wanted.contains(label)).take(wanted.len()).collect();
    assert_eq!(order, wanted, "Tab reaches them in reading order: {reached:?}");
    let simulation = w.get_by_label("Simulation scenarios");
    assert!(simulation.accesskit_node().is_disabled(), "greyed without a scenario");
    assert_eq!(simulation.accesskit_node().description().as_deref(), Some(NO_SCENARIO), "and a screen reader reads why");
}

/// The keys: Escape writes nothing and takes the card away, and Enter is OK while no box has the keyboard.
#[test]
fn escape_writes_nothing_and_enter_writes() {
    let _memory = Memory::on();
    let browser = Arc::new(Browser::default());
    let mut w = browser_window(&browser);
    ask_in_the_browser(&mut w);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().element("bpmn.ok").is_none(), "Escape is Cancel");
    assert!(browser.delivered.lock().unwrap().is_empty() && !w.state().is_modal_open(), "and nothing is written");
    ask_in_the_browser(&mut w);
    standing(|| {
        key(&mut w, Key::Enter, Modifiers::NONE);
        w.rest();
    });
    assert_eq!(browser.delivered.lock().unwrap().len(), 1, "Enter is OK");
}

/// From 3 To 1 is refused in the card, which stays; nothing is written.
#[test]
fn a_range_from_3_to_1_is_refused_in_the_card() {
    let dir = TempDir::new("bpmn-range");
    let (mut w, target) = desktop_card(&dir);
    type_into(&mut w, "bpmn.from", "3");
    type_into(&mut w, "bpmn.to", "1");
    press(&mut w, "bpmn.ok");
    w.rest();
    assert!(w.state().element("bpmn.ok").is_some(), "the card stays");
    assert!(w.query_by_label("Type page numbers from 1 to 3, with From not after To.").is_some(), "in words");
    assert!(!target.exists(), "nothing is written");
}

/// A range that holds no BPMN page is told in the engine's words.
#[test]
fn a_range_without_a_bpmn_page_gives_the_engines_words() {
    let dir = TempDir::new("bpmn-nopage");
    let (mut w, target) = desktop_card(&dir);
    type_into(&mut w, "bpmn.from", "2");
    type_into(&mut w, "bpmn.to", "3");
    press(&mut w, "bpmn.ok");
    w.rest();
    assert!(w.state().element("bpmn.ok").is_none(), "the run was started");
    let said = w.state().open_error().expect("told");
    assert!(said.contains(NO_ELEMENT) && said.contains("plan.bpmn"), "{said}");
    assert!(!target.exists(), "nothing is written");
}

/// The choices are kept for the session, and the card starts with them.
#[test]
fn the_choices_of_the_card_are_kept_for_the_session() {
    let _memory = Memory::on();
    let browser = Arc::new(Browser::default());
    let mut w = browser_window(&browser);
    ask_in_the_browser(&mut w);
    assert!(ticked(&w, "All pages with BPMN shapes") && ticked(&w, "Include shape data"), "the defaults of the spec");
    press(&mut w, "bpmn.details");
    press(&mut w, "bpmn.pages.range");
    standing(|| {
        press(&mut w, "bpmn.ok");
        w.rest();
    });
    ask_in_the_browser(&mut w);
    assert!(ticked(&w, "From") && !ticked(&w, "Include shape data"), "kept");
}

/// F1 on the card and its help button name the dialog `bpmn_export` and open the topic's section on the card; the card stays.
#[test]
fn help_on_the_card_of_a_process_model_opens_its_section_of_the_topic() {
    let dir = TempDir::new("bpmn-help");
    let (mut w, target) = desktop_card(&dir);
    key(&mut w, Key::F1, Modifiers::NONE);
    let help = w.state().window_state()["help"].clone();
    assert_eq!(
        (help["context"].as_str(), help["topic"].as_str(), help["anchor"].as_str()),
        (Some("dialog:bpmn_export"), Some("save-process-models"), Some("card")),
        "{help}"
    );
    run_command(&mut w, "window.help", json!({"close": true}));
    press(&mut w, "dialog.help.bpmn_export");
    w.rest();
    assert_eq!(w.state().window_state()["help"]["context"].as_str(), Some("dialog:bpmn_export"));
    assert!(w.state().element("bpmn.ok").is_some(), "the card stays open");
    assert!(!target.exists(), "help writes nothing");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the kinds and the files

/// Save As lists the process model after the draw.io kinds, and so does Export in the browser.
#[test]
fn save_as_and_export_list_the_process_model_after_the_diagram_kinds() {
    let asked = Asked::default();
    let mut w = dialog_window(Vec::new(), vec![None], &asked);
    save(&mut w);
    let request = last(&asked);
    let kinds = extensions(&request);
    let at = kinds.iter().position(|kind| *kind == "bpmn").unwrap_or_else(|| panic!("Save As offers it: {kinds:?}"));
    assert_eq!(kinds[at - 1..=at + 1], ["drawio.png", "bpmn", "excalidraw"]);
    assert_eq!(request.kinds[at].label, LABEL);

    let _memory = Memory::on();
    let browser = Arc::new(Browser::default());
    let mut w = browser_window(&browser);
    let ctx = w.ctx.clone();
    w.state_mut().export_dialog(&ctx);
    w.rest();
    let top = |w: &Window, kind: &str| w.state().element(&format!("name_card.kind.{kind}")).unwrap_or_else(|| panic!("{kind}")).rect.top();
    assert!(top(&w, "drawio.png") < top(&w, "bpmn") && top(&w, "bpmn") < top(&w, "excalidraw"), "after the draw.io kinds");
    assert!(w.query_by_label(LABEL).is_some());
}

/// A drawing saved as a process model says what the file does not hold, and closing it asks, because a shape a person drew is not in the file.
#[test]
fn save_as_a_process_model_says_what_it_does_not_hold_and_closing_it_asks() {
    let dir = TempDir::new("bpmn-save-as");
    let target = dir.file("mine.bpmn");
    let asked = Asked::default();
    let mut w = dialog_window(Vec::new(), vec![Some(target.clone())], &asked);
    let first = page_ids(&w)[0];
    rectangle(&mut w, first, 1.0, "task A");
    rectangle(&mut w, first, 3.0, "note");
    standing(|| save_as(&mut w));
    assert!(target.exists(), "written");
    let note = w.state().save_note().map(<[String]>::to_vec).unwrap_or_default();
    assert_eq!(note.first().map(String::as_str), Some(FIRST));
    assert!(note.iter().any(|part| part.starts_with("1 shape is not a BPMN shape and was not saved: note.")), "{note:?}");
    assert!(w.state().is_dirty(), "the file lacks a shape that was drawn");
    w.input_mut().viewports.entry(ViewportId::ROOT).or_default().events.push(ViewportEvent::Close);
    w.rest();
    assert!(w.state().prompt_open(), "closing asks");
    assert!(w.query_by_label_contains("Some of this drawing is not in its file.").is_some(), "and says why");
}

/// A drawing opened from a `.bpmn` file saves first as a process model, in that file's folder and under its name.
#[test]
fn a_drawing_opened_from_a_process_model_starts_in_its_folder_with_that_kind_first() {
    let dir = TempDir::new("bpmn-opened");
    let path = dir.file("model.bpmn");
    std::fs::write(
        &path,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <definitions xmlns=\"http://www.omg.org/spec/BPMN/20100524/MODEL\" xmlns:bpmndi=\"http://www.omg.org/spec/BPMN/20100524/DI\" xmlns:dc=\"http://www.omg.org/spec/DD/20100524/DC\" targetNamespace=\"urn:test\">\n\
         <process id=\"p\"><task id=\"t1\" name=\"Pay\"/></process>\n\
         <bpmndi:BPMNDiagram id=\"d\"><bpmndi:BPMNPlane id=\"pl\" bpmnElement=\"p\"><bpmndi:BPMNShape id=\"s1\" bpmnElement=\"t1\"><dc:Bounds x=\"100\" y=\"100\" width=\"100\" height=\"80\"/></bpmndi:BPMNShape></bpmndi:BPMNPlane></bpmndi:BPMNDiagram>\n\
         </definitions>\n",
    )
    .unwrap();
    let asked = Asked::default();
    let mut w = dialog_window(vec![path], vec![None], &asked);
    open_with_the_dialog(&mut w);
    save(&mut w);
    let request = last(&asked);
    assert_eq!((request.name.as_str(), extensions(&request).first().copied()), ("model.bpmn", Some("bpmn")), "{request:?}");
    assert_eq!(request.directory.as_deref(), Some(dir.path()), "in the folder the model came from");
}

/// A Save As over a fuller model of the drawing raises the card with the engine's words and lines, writes nothing while it asks, and Replace writes the file.
#[test]
fn a_save_as_over_a_fuller_model_asks_and_replace_writes_it() {
    let dir = TempDir::new("bpmn-fuller");
    let target = dir.file("plan.bpmn");
    let asked = Asked::default();
    let mut w = dialog_window(Vec::new(), vec![Some(target.clone())], &asked);
    let first = page_ids(&w)[0];
    rectangle(&mut w, first, 1.0, "task A");
    standing(|| w.state_mut().execute("file.export", &json!({"path": target.to_str().unwrap()}))).unwrap();
    let fuller = std::fs::read_to_string(&target).unwrap().replace(r#"isExecutable="false""#, r#"isExecutable="true""#);
    std::fs::write(&target, &fuller).unwrap();
    standing(|| save_as(&mut w));
    assert!(w.query_by_label("Replace the Model?").is_some() && w.query_by_label("1 technical detail").is_some());
    assert_eq!(std::fs::read_to_string(&target).unwrap(), fuller, "nothing is written while it asks");
    standing(|| {
        press(&mut w, "replace_model.replace");
        w.rest();
    });
    assert!(w.query_by_label("Replace the Model?").is_none());
    assert_ne!(std::fs::read_to_string(&target).unwrap(), fuller);
}
