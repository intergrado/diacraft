//! Where a BPMN file shows each shape and line of a drawing (section J). The plain values of the file are made by hand, in the place of the reading of
//! the drawing (`write::seams`); the drawing is made with the commands, and the places, labels and colors in the written file are what the drawing has.

use std::cell::RefCell;
use std::sync::Arc;

use diacraft_bpmn::write::model::{
    Artifact, Collaboration, Common, Data, DataFlow, DataKind, Diagram, Direction, File, Gateway, Key, Lane, LaneSet, MessageFlow, Node, NodeKind,
    Page, Participant, Plane, Position, Process, Repeats, Scope, Sequence, SubProcess, Task, Text, Work,
};
use diacraft_doc::{Cell, CellAddr, Document};
use diacraft_engine::Session;
use diacraft_engine::bpmnfile::write::seams::with_elements;
use diacraft_engine::bpmnfile::written::Told;
use diacraft_engine::draw::typing_target;
use serde_json::{Value, json};

use crate::support::native_common::{Dir, PINNED};
use crate::support::sheet_rows::add_row_with;
use crate::{blank_session, run};

thread_local! {
    static FILE: RefCell<File> = RefCell::new(File::default());
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the written file

pub(super) struct Written {
    pub xml: String,
    pub answer: Value,
}

impl Written {
    pub(super) fn count(&self, class: &str) -> u64 {
        let notes = self.answer["written"]["notes"].as_array().unwrap();
        notes.iter().find(|note| note["class"] == class).map_or(0, |note| note["count"].as_u64().unwrap())
    }

    /// The block of the shape or the edge (`tag`) of the drawing's shape `id` on page 1: the element whose id ends with the page and the shape, or with them and `_line`.
    fn block(&self, tag: &str, id: u32) -> &str {
        let suffixes = [format!("_1_{id}"), format!("_1_{id}_line")];
        let open = format!("<bpmndi:{tag} ");
        let close = format!("</bpmndi:{tag}>");
        let mut from = 0;
        while let Some(at) = self.xml[from..].find(&open).map(|at| at + from) {
            let end = self.xml[at..].find(&close).map_or(self.xml.len(), |end| at + end);
            let head = &self.xml[at..at + self.xml[at..].find('>').unwrap()];
            let element = head.split("bpmnElement=\"").nth(1).and_then(|rest| rest.split('"').next());
            if element.is_some_and(|element| suffixes.iter().any(|suffix| element.ends_with(suffix.as_str()))) {
                return &self.xml[at..end];
            }
            from = end;
        }
        panic!("no {tag} of the shape {id} in\n{}", self.xml);
    }

    /// The box of the shape `id`: x, y, width, height.
    fn bounds(&self, id: u32) -> [f64; 4] {
        boxes(self.block("BPMNShape", id))[0]
    }

    /// The box of the label of the shape `id`.
    fn label(&self, id: u32) -> [f64; 4] {
        boxes(self.block("BPMNShape", id))[1]
    }

    fn points(&self, id: u32) -> Vec<(f64, f64)> {
        let block = self.block("BPMNEdge", id);
        block.split("<di:waypoint ").skip(1).map(|rest| (number(rest, "x"), number(rest, "y"))).collect()
    }

    /// The place of the first opening tag that starts with `start`.
    fn tag(&self, start: &str) -> &str {
        let at = self.xml.find(start).unwrap_or_else(|| panic!("no {start} in\n{}", self.xml));
        &self.xml[at..at + self.xml[at..].find('>').unwrap()]
    }
}

fn made(_: &Document, _: &[u32], _: &mut Told) -> File {
    FILE.with(|file| file.borrow().clone())
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the plain values of a file

pub(super) fn text(value: &str) -> Text {
    Text::from(value)
}

pub(super) fn common(key: Key, name: &str) -> Common {
    Common { key, name: text(name), documentation: text(""), categories: Vec::new(), rows: Vec::new(), settings: Arc::default() }
}

pub(super) fn key(page: u32, shape: u32) -> Key {
    Key::Shape { page, shape }
}

pub(super) fn node(key: Key, name: &str, kind: NodeKind) -> Node {
    Node { common: common(key, name), kind, roles: Vec::new(), default: None, inputs: Vec::new(), outputs: Vec::new() }
}

pub(super) fn task(key: Key, name: &str) -> Node {
    node(key, name, NodeKind::Activity { work: Work::Task { task: Task::Plain, script: text("") }, repeats: Repeats::No, is_compensation: false })
}

pub(super) fn event(key: Key, name: &str, position: Position) -> Node {
    node(key, name, NodeKind::Event { position, triggers: Vec::new(), is_parallel: false, attached_to: None })
}

pub(super) fn sequence(key: Key, source: Key, target: Key) -> Sequence {
    Sequence { common: common(key, ""), source, target, condition: None }
}

pub(super) fn object(key: Key) -> Data {
    Data { common: common(key, ""), kind: DataKind::Object { is_collection: false, state: text(""), shared: None } }
}

pub(super) fn diagram(name: &str) -> Diagram {
    Diagram { name: text(name), documentation: text(""), resolution: 0.0, page: Default::default(), shapes: Vec::new(), edges: Vec::new() }
}

pub(super) fn one_page(page: u32, content: Scope) -> Page {
    let process = Process { common: common(Key::PageProcess(page), "Page-1"), is_public: None, content, page_rows: Vec::new() };
    Page { page, plane: Plane::Process, collaboration: None, processes: vec![process], diagram: diagram("Page-1"), settings: Arc::default() }
}

pub(super) fn file_of(pages: Vec<Page>) -> File {
    File { version: text("0.3.1"), pages, ..File::default() }
}

/// A file whose one page holds `content`.
pub(super) fn holding(page: u32, content: Scope) -> File {
    file_of(vec![one_page(page, content)])
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the drawing

/// A drawing of one empty page, US Letter upright: 8.5 by 11 in.
pub(super) fn session() -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = blank_session();
    s.pin_clock(Some(PINNED));
    run(&mut s, "page.size", json!({"width": 8.5, "height": 11.0}));
    s
}

pub(super) fn page_id(s: &Session) -> u32 {
    s.document().unwrap().first_foreground_page().unwrap().id
}

pub(super) fn drawn(s: &mut Session, tool: &str, from: [f64; 2], to: [f64; 2]) -> u32 {
    let page = page_id(s);
    let made = run(s, "shape.draw", json!({"page": page, "tool": tool, "points": [from, to]}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// A rectangle `width` by `height` in with its middle at (`x`, `y`).
fn rect(s: &mut Session, x: f64, y: f64, width: f64, height: f64) -> u32 {
    drawn(s, "rectangle", [x - width / 2.0, y - height / 2.0], [x + width / 2.0, y + height / 2.0])
}

/// A circle 0.3125 in across with its middle at (`x`, `y`).
fn circle(s: &mut Session, x: f64, y: f64) -> u32 {
    drawn(s, "ellipse", [x - 0.15625, y - 0.15625], [x + 0.15625, y + 0.15625])
}

pub(super) fn connect(s: &mut Session, from: u32, to: u32) -> u32 {
    let made = run(s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

fn words(s: &mut Session, id: u32, words: &str) {
    run(s, "shape.set_text", json!({"id": id, "text": words}));
}

fn set(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": formula}));
}

/// Gives the cell `cell` of the shape `id` the formula `formula` and no saved value, as a file may hold it: a cell that is set keeps its last number when its formula comes to none.
fn hold_formula(s: &mut Session, id: u32, cell: &str, formula: &str) {
    s.edit("Test edit", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let k = page.shapes.iter().position(|shape| shape.id == id).unwrap();
        let sheet = Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(k).unwrap()).sheet);
        sheet.set_cell(&CellAddr::direct(cell), Cell::with_formula(formula, None)).unwrap();
        Ok(())
    })
    .unwrap();
}

/// Gives the shape `id` the row `name` of `section` with the value `formula`.
fn add_row(s: &mut Session, id: u32, section: &str, name: &str, formula: &str) {
    add_row_with(s, &json!({"id": id}), section, name, formula);
}

/// Gives the page the `User` row `name` with the value `number`.
fn keep_on_page(s: &mut Session, name: &str, number: &str) {
    let page = page_id(s);
    add_row_with(s, &json!({"page": page}), "User", name, number);
}

fn set_page(s: &mut Session, cell: &str, formula: &str) {
    let page = page_id(s);
    run(s, "sheet.set_cell", json!({"page": page, "cell": cell, "formula": formula}));
}

pub(super) fn export(s: &mut Session, file: File) -> Written {
    let dir = Dir::new();
    FILE.with(|held| *held.borrow_mut() = file);
    let answer = with_elements(made, || run(s, "file.export", json!({"path": dir.path("a.bpmn")})));
    Written { xml: String::from_utf8(dir.read("a.bpmn")).unwrap(), answer }
}

fn refusal(s: &mut Session, file: File) -> String {
    let dir = Dir::new();
    FILE.with(|held| *held.borrow_mut() = file);
    let words = with_elements(made, || s.execute("file.export", &json!({"path": dir.path("a.bpmn")})).unwrap_err().to_string());
    assert!(dir.files().is_empty(), "{words}");
    words
}

fn number(from: &str, name: &str) -> f64 {
    let rest = from.split(&format!("{name}=\"")).nth(1).unwrap();
    rest.split('"').next().unwrap().parse().unwrap()
}

fn boxes(block: &str) -> Vec<[f64; 4]> {
    let tags = block.split("<dc:Bounds ").skip(1);
    tags.map(|rest| [number(rest, "x"), number(rest, "y"), number(rest, "width"), number(rest, "height")]).collect()
}

fn near(found: [f64; 4], wanted: [f64; 4]) {
    let off = found.iter().zip(wanted).any(|(a, b)| (a - b).abs() > 0.01);
    assert!(!off, "found {found:?}, wanted {wanted:?}");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the tests

#[test]
fn v1_a_start_event_a_task_and_a_flow_stand_where_the_drawing_has_them() {
    let mut s = session();
    let start = circle(&mut s, 1.0, 10.0);
    let pay = rect(&mut s, 3.0, 10.0, 1.0, 0.75);
    words(&mut s, pay, "Pay");
    let flow = connect(&mut s, start, pay);
    let page = page_id(&s);
    let content = Scope {
        nodes: vec![event(key(page, start), "", Position::Start), task(key(page, pay), "Pay")],
        flows: vec![sequence(key(page, flow), key(page, start), key(page, pay))],
        ..Scope::default()
    };
    let written = export(&mut s, holding(page, content));
    near(written.bounds(start), [81.0, 81.0, 30.0, 30.0]);
    near(written.bounds(pay), [240.0, 60.0, 96.0, 72.0]);
    assert_eq!(written.points(flow), [(111.0, 96.0), (240.0, 96.0)]);
    assert!(written.block("BPMNShape", pay).contains("<bpmndi:BPMNLabel/>"), "{}", written.xml);
    assert!(!written.block("BPMNShape", start).contains("BPMNLabel"), "{}", written.xml);
    assert!(!written.xml.contains("color:"), "a plain drawing gives no color: {}", written.xml);
    let plane = written.tag("<bpmndi:BPMNPlane ");
    for attribute in ["diacraft:pageX=\"0\"", "diacraft:pageY=\"0\"", "diacraft:pageWidth=\"816\"", "diacraft:pageHeight=\"1056\""] {
        assert!(plane.contains(attribute), "{attribute}: {plane}");
    }
    assert!(written.tag("<bpmndi:BPMNDiagram ").contains("resolution=\"96\""));
}

#[test]
fn v23_the_units_and_the_origin_of_an_opened_file_come_back() {
    let mut s = session();
    let pay = rect(&mut s, 1.0, 10.125, 1.0, 0.75);
    keep_on_page(&mut s, "bpmn_resolution", "72");
    keep_on_page(&mut s, "bpmn_origin_x", "264");
    keep_on_page(&mut s, "bpmn_origin_y", "84");
    let page = page_id(&s);
    let content = |s: &Session| Scope { nodes: vec![task(key(page_id(s), pay), "")], ..Scope::default() };
    let held = holding(page, content(&s));
    let written = export(&mut s, held);
    near(written.bounds(pay), [300.0, 120.0, 72.0, 54.0]);
    assert!(written.tag("<bpmndi:BPMNDiagram ").contains("resolution=\"72\""));
    let plane = written.tag("<bpmndi:BPMNPlane ");
    assert!(plane.contains("diacraft:pageX=\"264\"") && plane.contains("diacraft:pageY=\"84\""), "{plane}");
    set(&mut s, pay, "PinX", "2 in");
    let held = holding(page, content(&s));
    let moved = export(&mut s, held);
    near(moved.bounds(pay), [372.0, 120.0, 72.0, 54.0]);
}

#[test]
fn v24_a_shape_left_of_the_page_moves_the_diagram_and_a_turned_one_is_upright() {
    let mut s = session();
    let start = circle(&mut s, -1.0, 10.0);
    let pay = rect(&mut s, 3.0, 10.0, 1.0, 0.75);
    set(&mut s, pay, "Angle", "90 deg");
    let page = page_id(&s);
    let content = Scope { nodes: vec![event(key(page, start), "", Position::Start), task(key(page, pay), "")], ..Scope::default() };
    let written = export(&mut s, holding(page, content));
    near(written.bounds(start), [0.0, 81.0, 30.0, 30.0]);
    near(written.bounds(pay), [240.0 + 111.0 + 12.0, 48.0, 72.0, 96.0]);
    assert!(written.tag("<bpmndi:BPMNPlane ").contains("diacraft:pageX=\"111\""), "{}", written.xml);
    assert!(!written.xml.contains("=\"-"), "no number is below 0: {}", written.xml);
    assert_eq!(written.count("bpmn_write_turned"), 1);
}

#[test]
fn v25_colors_a_moved_label_and_a_curved_flow() {
    let mut s = session();
    let start = circle(&mut s, 1.0, 10.0);
    let pay = rect(&mut s, 3.0, 8.0, 1.0, 0.75);
    words(&mut s, start, "Go");
    for (cell, formula) in [("TxtPinX", "Width*0.5"), ("TxtPinY", "Height*0.5-0.4 in"), ("TxtWidth", "1 in"), ("TxtHeight", "0.25 in")] {
        set(&mut s, start, cell, formula);
    }
    set(&mut s, pay, "FillForegnd", "RGB(255,204,0)");
    set(&mut s, pay, "LineColor", "RGB(0,51,102)");
    let flow = connect(&mut s, start, pay);
    run(&mut s, "connector.style", json!({"ids": [flow], "style": "curved"}));
    let page = page_id(&s);
    let content = Scope {
        nodes: vec![event(key(page, start), "Go", Position::Start), task(key(page, pay), "")],
        flows: vec![sequence(key(page, flow), key(page, start), key(page, pay))],
        ..Scope::default()
    };
    let written = export(&mut s, holding(page, content));
    let shape = written.block("BPMNShape", pay);
    assert!(shape.contains("color:background-color=\"#ffcc00\"") && shape.contains("color:border-color=\"#003366\""), "{shape}");
    assert!(!written.block("BPMNShape", start).contains("color:"), "{}", written.xml);
    // The box of the words: the block less the margins of 4 pt that a drawn shape has.
    near(written.label(start), [53.333, 127.733, 85.333, 13.333]);
    assert!(written.points(flow).len() > 2, "{:?}", written.points(flow));
    assert_eq!(written.count("bpmn_write_curves_straightened"), 1);
}

/// A white fill and a black line are written where the shape sets them itself. An `.odg` file states the whole look of every shape, for programs that know no masters, so there a cell
/// says nothing of that.
#[test]
fn a_plain_color_is_written_where_the_shape_sets_it_and_not_where_it_states_its_whole_look() {
    let mut s = session();
    let pay = rect(&mut s, 3.0, 10.0, 1.0, 0.75);
    let page = page_id(&s);
    let colors = |s: &mut Session| {
        let written = export(s, holding(page, Scope { nodes: vec![task(key(page, pay), "Pay")], ..Scope::default() }));
        let shape = written.block("BPMNShape", pay);
        [r##"background-color="#ffffff""##, r##"border-color="#000000""##, r##"background-color="#ffcc00""##].map(|color| shape.contains(color))
    };
    set(&mut s, pay, "FillForegnd", "RGB(255,255,255)");
    assert_eq!(colors(&mut s), [true, false, false], "only the fill is set");
    set(&mut s, pay, "LineColor", "RGB(0,0,0)");
    assert_eq!(colors(&mut s), [true, true, false]);
    for (cell, formula) in [("FillPattern", "1"), ("LinePattern", "1"), ("LineWeight", "0.01 in"), ("VerticalAlign", "1")] {
        set(&mut s, pay, cell, formula);
    }
    assert_eq!(colors(&mut s), [true, true, false], "a person can set all of these, and the margins of the words are not stated");
    for margin in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        set(&mut s, pay, margin, "4 pt");
    }
    assert_eq!(colors(&mut s), [false; 3], "the whole look is stated");
    set(&mut s, pay, "FillForegnd", "RGB(255,204,0)");
    assert_eq!(colors(&mut s), [false, false, true], "a color that is not the plain one is always written");
}

/// In a drawing that never was an `.odg` file, a white fill and a black line that a person chose for a figure of the BPMN stencil are in the file, whatever else of its look they chose.
#[test]
fn a_white_fill_and_a_black_line_that_a_person_chose_are_written() {
    let dir = Dir::new();
    let mut s = session();
    let page = page_id(&s);
    let task = run(&mut s, "shape.drop", json!({"page": page, "stencil": "bpmn", "master": "bpmn.task", "x": 3.0, "y": 5.0}))["id"].clone();
    let mut colors = |params: Value| {
        if !params.is_null() {
            run(&mut s, "shape.format", params);
        }
        run(&mut s, "file.export", json!({"path": dir.path("chosen.bpmn"), "drop_unread": true}));
        let file = String::from_utf8(dir.read("chosen.bpmn")).unwrap();
        [r##"background-color="#ffffff""##, r##"border-color="#000000""##].map(|color| file.contains(color))
    };
    assert_eq!(colors(Value::Null), [false; 2], "nobody chose a color");
    assert_eq!(colors(json!({"page": page, "ids": [task], "fill": "#ffffff", "line": "#000000"})), [true; 2]);
    assert_eq!(colors(json!({"page": page, "ids": [task], "weight": 2.0, "pattern": 2, "fill_pattern": 1})), [true; 2], "more of the look is chosen");
}

/// The block of a level flow has no height: what a file has is the box of the words, round the middle of the block.
#[test]
fn the_label_of_a_flow_is_the_box_of_its_words_at_the_middle_of_the_flow() {
    let mut s = session();
    let [from, to] = [314.3184, 478.1368].map(|middle| rect(&mut s, middle / 96.0, 5.0, 1.0, 1.0));
    let flow = connect(&mut s, from, to);
    words(&mut s, flow, "Go");
    let page = page_id(&s);
    let content = Scope {
        nodes: vec![task(key(page, from), ""), task(key(page, to), "")],
        flows: vec![sequence(key(page, flow), key(page, from), key(page, to))],
        ..Scope::default()
    };
    let written = export(&mut s, holding(page, content));
    let points = written.points(flow);
    assert_eq!((points[0].0, points[1].0), (362.318, 430.137), "{}", written.xml);
    let [x, y, width, height] = boxes(written.block("BPMNEdge", flow))[0];
    let middle = (x + width / 2.0, y + height / 2.0);
    assert!((middle.0 - 396.228).abs() < 0.001 && (middle.1 - points[0].1).abs() < 0.001, "{}", written.xml);
    assert!((5.0..60.0).contains(&width) && (5.0..30.0).contains(&height), "the size of two letters: {}", written.xml);
}

/// A shape drawn with a tool holds the cells of its text block and has no master to compare them with: its label has a box once the block is not the whole of the shape's.
#[test]
fn a_drawn_task_gives_its_label_a_box_when_its_words_are_moved() {
    let mut s = session();
    let pay = rect(&mut s, 3.0, 10.0, 1.0, 0.75);
    words(&mut s, pay, "Pay");
    let page = page_id(&s);
    let content = || Scope { nodes: vec![task(key(page, pay), "Pay")], ..Scope::default() };
    let written = export(&mut s, holding(page, content()));
    assert!(written.block("BPMNShape", pay).contains("<bpmndi:BPMNLabel/>"), "{}", written.xml);
    set(&mut s, pay, "TxtPinY", "Height*0.5-0.25 in");
    let written = export(&mut s, holding(page, content()));
    // The block is the whole of the shape's, moved; the label is the box of the words in it, less the margins of 4 pt.
    near(written.label(pay), [245.333, 89.333, 85.333, 61.333]);
}

/// `shape.set_text` puts the words where typing on the shape goes. On a figure of several members that is the member that holds its name, and the page shows them in its
/// block, which is the block of the group.
#[test]
fn words_on_a_figure_itself_have_a_label_where_the_page_shows_them() {
    let mut s = session();
    let page = page_id(&s);
    let start = run(&mut s, "shape.drop", json!({"page": page, "stencil": "bpmn", "master": "bpmn.start-event", "x": 2.0, "y": 2.0}));
    let start = u32::try_from(start["id"].as_u64().unwrap()).unwrap();
    let content = || Scope { nodes: vec![event(key(page, start), "", Position::Start)], ..Scope::default() };
    let written = export(&mut s, holding(page, content()));
    assert!(!written.xml.contains("BPMNLabel"), "an event with no words has no label: {}", written.xml);
    words(&mut s, start, "Begin");
    let member = typing_target(s.document().unwrap(), page, start);
    run(&mut s, "sheet.set_cell", json!({"id": member, "cell": "Char.Color", "formula": "RGB(0,51,102)"}));
    let written = export(&mut s, holding(page, content()));
    // The box of the words in the bundled faces: the margins of 2 pt under the lower edge of the circle, middle under middle, one line of 8 pt.
    near(written.label(start), [177.144, 881.667, 29.711, 12.805]);
    assert!(written.block("BPMNShape", start).contains("#003366"), "{}", written.xml);
}

#[test]
fn a_page_with_a_drawing_scale_is_written_as_it_looks() {
    let mut s = session();
    set_page(&mut s, "DrawingScale", "50 in");
    set_page(&mut s, "PageScale", "1 in");
    set_page(&mut s, "PageWidth", "425 in");
    set_page(&mut s, "PageHeight", "550 in");
    let pay = drawn(&mut s, "rectangle", [1.0, 10.0], [2.0, 10.75]);
    for (cell, formula) in [("Width", "50 in"), ("Height", "37.5 in"), ("PinX", "75 in"), ("PinY", "518.75 in")] {
        set(&mut s, pay, cell, formula);
    }
    let page = page_id(&s);
    let written = export(&mut s, holding(page, Scope { nodes: vec![task(key(page, pay), "")], ..Scope::default() }));
    near(written.bounds(pay), [96.0, 24.0, 96.0, 72.0]);
    let plane = written.tag("<bpmndi:BPMNPlane ");
    assert!(plane.contains("diacraft:pageWidth=\"816\"") && plane.contains("diacraft:pageHeight=\"1056\""), "{plane}");
}

#[test]
fn a_metric_page_is_written_by_its_size_on_paper() {
    let mut s = session();
    set_page(&mut s, "PageWidth", "210 mm");
    set_page(&mut s, "PageHeight", "297 mm");
    let pay = rect(&mut s, 2.0, 2.0, 1.0, 1.0);
    let page = page_id(&s);
    let written = export(&mut s, holding(page, Scope { nodes: vec![task(key(page, pay), "")], ..Scope::default() }));
    let plane = written.tag("<bpmndi:BPMNPlane ");
    let width = number(plane, "diacraft:pageWidth");
    assert!((width - 210.0 / 25.4 * 96.0).abs() < 0.01, "{plane}");
    near(written.bounds(pay), [144.0, (297.0 / 25.4 - 2.5) * 96.0, 96.0, 96.0]);
}

#[test]
fn a_member_of_a_group_in_a_group_stands_where_it_is_drawn() {
    let mut s = session();
    let inner = rect(&mut s, 2.0, 8.0, 1.0, 1.0);
    let other = rect(&mut s, 4.0, 8.0, 1.0, 1.0);
    let page = page_id(&s);
    let group = run(&mut s, "shape.group", json!({"page": page, "ids": [inner, other]}))["id"].as_u64().unwrap();
    let third = rect(&mut s, 6.0, 8.0, 1.0, 1.0);
    run(&mut s, "shape.group", json!({"page": page, "ids": [group, third]}));
    let written = export(&mut s, holding(page, Scope { nodes: vec![task(key(page, inner), "")], ..Scope::default() }));
    near(written.bounds(inner), [144.0, 240.0, 96.0, 96.0]);
}

#[test]
fn a_shape_mirrored_both_ways_is_not_turned() {
    let mut s = session();
    let pay = rect(&mut s, 3.0, 10.0, 1.0, 0.75);
    set(&mut s, pay, "FlipX", "1");
    set(&mut s, pay, "FlipY", "1");
    let page = page_id(&s);
    let written = export(&mut s, holding(page, Scope { nodes: vec![task(key(page, pay), "")], ..Scope::default() }));
    near(written.bounds(pay), [240.0, 60.0, 96.0, 72.0]);
    assert_eq!(written.count("bpmn_write_turned"), 0);
}

/// Two pools with a lane each, one with its heading at the side and one with its heading on top.
#[test]
fn pools_and_lanes_say_which_way_their_lanes_lie_and_come_first() {
    let mut s = session();
    let inside = rect(&mut s, 2.0, 9.0, 1.0, 0.75);
    let flat = rect(&mut s, 3.0, 9.0, 4.0, 2.0);
    let flat_lane = rect(&mut s, 3.25, 9.0, 3.5, 2.0);
    let upright = rect(&mut s, 3.0, 5.0, 4.0, 2.0);
    let upright_lane = rect(&mut s, 3.0, 4.75, 4.0, 1.5);
    for (id, width, height) in
        [(flat, "0.5 in", "Height"), (flat_lane, "0.25 in", "Height"), (upright, "Width", "0.5 in"), (upright_lane, "Width", "0.25 in")]
    {
        set(&mut s, id, "TxtWidth", width);
        set(&mut s, id, "TxtHeight", height);
    }
    let page = page_id(&s);
    let lane = |id: u32| Lane { common: common(key(page, id), ""), members: Vec::new() };
    let process = |frame: u32, lane_id: u32, nodes: Vec<Node>| Process {
        common: common(Key::PoolProcess { page, shape: frame }, ""),
        is_public: None,
        content: Scope { lanes: vec![LaneSet { name: text(""), lanes: vec![lane(lane_id)], ..LaneSet::default() }], nodes, ..Scope::default() },
        page_rows: Vec::new(),
    };
    let participant =
        |frame: u32| Participant { common: common(key(page, frame), ""), process: Some(Key::PoolProcess { page, shape: frame }), is_many: false };
    let collaboration = Collaboration {
        common: common(Key::Collaboration(page), ""),
        participants: vec![participant(upright), participant(flat)],
        flows: Vec::new(),
        artifacts: Vec::new(),
        page_rows: Vec::new(),
    };
    let processes = vec![process(flat, flat_lane, vec![task(key(page, inside), "")]), process(upright, upright_lane, Vec::new())];
    let file = file_of(vec![Page {
        page,
        plane: Plane::Collaboration,
        collaboration: Some(collaboration),
        processes,
        diagram: diagram("Page-1"),
        settings: Arc::default(),
    }]);
    let written = export(&mut s, file);
    for (id, horizontal) in [(flat, "true"), (flat_lane, "true"), (upright, "false"), (upright_lane, "false")] {
        let block = written.block("BPMNShape", id);
        assert!(block.contains(&format!("isHorizontal=\"{horizontal}\"")), "{id}: {block}");
    }
    let order = [flat, flat_lane, upright, upright_lane, inside].map(|id| written.xml.find(written.block("BPMNShape", id)).unwrap());
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "{order:?}\n{}", written.xml);
}

#[test]
fn a_sub_process_is_open_or_shut_and_stands_before_what_it_holds() {
    let mut s = session();
    // The task inside is drawn first, so that the sub-process stands over it in the drawing.
    let inside = rect(&mut s, 2.0, 8.0, 1.0, 0.75);
    let open = rect(&mut s, 2.5, 8.0, 4.0, 2.0);
    let early = circle(&mut s, 6.0, 8.0);
    let shut = rect(&mut s, 6.0, 6.0, 1.0, 0.75);
    let host = rect(&mut s, 6.0, 8.0, 1.0, 0.75);
    let marked = rect(&mut s, 2.0, 3.0, 0.5, 0.5);
    let unmarked = rect(&mut s, 3.0, 3.0, 0.5, 0.5);
    add_row(&mut s, open, "User", "msvStructureType", "\"Container\"");
    add_row(&mut s, marked, "Prop", "BpmnMarkerVisible", "TRUE");
    add_row(&mut s, unmarked, "Prop", "BpmnMarkerVisible", "FALSE");
    let page = page_id(&s);
    let sub = |id: u32, content: Scope| {
        let work = Work::SubProcess { sort: SubProcess::Plain, is_triggered: false, content, page_rows: Vec::new() };
        node(key(page, id), "", NodeKind::Activity { work, repeats: Repeats::No, is_compensation: false })
    };
    let gateway = |id: u32| node(key(page, id), "", NodeKind::Gateway(Gateway::Exclusive));
    let mut boundary = event(key(page, early), "", Position::Intermediate);
    if let NodeKind::Event { attached_to, .. } = &mut boundary.kind {
        *attached_to = Some(key(page, host));
    }
    let content = Scope {
        nodes: vec![
            sub(open, Scope { nodes: vec![task(key(page, inside), "")], ..Scope::default() }),
            sub(shut, Scope::default()),
            boundary,
            task(key(page, host), ""),
            gateway(marked),
            gateway(unmarked),
        ],
        ..Scope::default()
    };
    let written = export(&mut s, holding(page, content));
    assert!(written.block("BPMNShape", open).contains("isExpanded=\"true\""), "{}", written.xml);
    assert!(written.block("BPMNShape", shut).contains("isExpanded=\"false\""), "{}", written.xml);
    assert!(written.block("BPMNShape", marked).contains("isMarkerVisible=\"true\""), "{}", written.xml);
    assert!(written.block("BPMNShape", unmarked).contains("isMarkerVisible=\"false\""), "{}", written.xml);
    let at = |id: u32| written.xml.find(written.block("BPMNShape", id)).unwrap();
    assert!(at(open) < at(inside), "{}", written.xml);
    assert!(at(host) < at(early), "{}", written.xml);
}

#[test]
fn a_connector_with_jumps_rounded_corners_and_arrows_gives_its_corners_alone() {
    let mut s = session();
    let (a, b) = (rect(&mut s, 1.0, 8.0, 1.0, 0.75), rect(&mut s, 6.0, 8.0, 1.0, 0.75));
    let (c, d) = (rect(&mut s, 3.5, 10.0, 1.0, 0.75), rect(&mut s, 3.5, 6.0, 1.0, 0.75));
    let flow = connect(&mut s, a, b);
    let crossing = connect(&mut s, c, d);
    set(&mut s, flow, "Rounding", "0.25 in");
    set(&mut s, flow, "EndArrow", "13");
    set(&mut s, flow, "BeginArrow", "4");
    let page = page_id(&s);
    let content = Scope {
        nodes: [a, b, c, d].map(|id| task(key(page, id), "")).to_vec(),
        flows: vec![sequence(key(page, flow), key(page, a), key(page, b)), sequence(key(page, crossing), key(page, c), key(page, d))],
        ..Scope::default()
    };
    let written = export(&mut s, holding(page, content));
    assert_eq!(written.points(flow), [(144.0, 288.0), (528.0, 288.0)]);
    assert_eq!(written.points(crossing), [(336.0, 132.0), (336.0, 444.0)]);
}

#[test]
fn a_connector_that_draws_no_path_has_the_middles_of_its_ends() {
    let mut s = session();
    let (a, b) = (rect(&mut s, 1.0, 8.0, 1.0, 0.75), rect(&mut s, 4.0, 6.0, 1.0, 0.75));
    let flow = connect(&mut s, a, b);
    set(&mut s, flow, "Geometry1.NoShow", "1");
    let page = page_id(&s);
    let content = Scope {
        nodes: [a, b].map(|id| task(key(page, id), "")).to_vec(),
        flows: vec![sequence(key(page, flow), key(page, a), key(page, b))],
        ..Scope::default()
    };
    let written = export(&mut s, holding(page, content));
    assert_eq!(written.points(flow), [(96.0, 288.0), (384.0, 480.0)]);
}

#[test]
fn a_curve_that_needs_many_pieces_gives_64_and_is_counted_once() {
    let mut s = session();
    let a = rect(&mut s, 1.0, 8.0, 1.0, 0.75);
    let line = drawn(&mut s, "arc", [1.0, 1.0], [301.0, 301.0]);
    let page = page_id(&s);
    let content =
        Scope { nodes: vec![task(key(page, a), "")], flows: vec![sequence(key(page, line), key(page, a), key(page, a))], ..Scope::default() };
    let written = export(&mut s, holding(page, content));
    assert_eq!(written.points(line).len(), 65, "{:?}", written.points(line));
    assert_eq!(written.count("bpmn_write_curves_straightened"), 1);
}

#[test]
fn data_messages_and_events_on_an_edge_name_what_they_are_drawn_to() {
    let mut s = session();
    let outer = rect(&mut s, 1.0, 9.0, 1.0, 0.75);
    let open = rect(&mut s, 4.0, 9.0, 3.0, 2.0);
    let on_edge = circle(&mut s, 2.5, 9.0);
    let pay = rect(&mut s, 4.0, 9.0, 1.0, 0.75);
    let data = rect(&mut s, 4.0, 6.0, 0.5, 0.75);
    let letter = rect(&mut s, 6.0, 4.0, 0.5, 0.25);
    let reply = rect(&mut s, 8.0, 9.0, 1.0, 0.75);
    add_row(&mut s, letter, "Prop", "BpmnInitiating", "FALSE");
    let into = connect(&mut s, data, pay);
    let flow = connect(&mut s, outer, on_edge);
    let message = connect(&mut s, pay, reply);
    words(&mut s, into, "reads");
    let page = page_id(&s);
    let mut paid = task(key(page, pay), "");
    paid.inputs = vec![DataFlow { common: common(key(page, into), ""), data: key(page, data), is_half: false }];
    let work = Work::SubProcess {
        sort: SubProcess::Plain,
        is_triggered: false,
        content: Scope { nodes: vec![event(key(page, on_edge), "", Position::Start), paid], data: vec![object(key(page, data))], ..Scope::default() },
        page_rows: Vec::new(),
    };
    let sub = node(key(page, open), "", NodeKind::Activity { work, repeats: Repeats::No, is_compensation: false });
    let content = Scope {
        nodes: vec![task(key(page, outer), ""), sub, task(key(page, reply), "")],
        flows: vec![sequence(key(page, flow), key(page, outer), key(page, open))],
        ..Scope::default()
    };
    let process = Process { common: common(Key::PageProcess(page), ""), is_public: None, content, page_rows: Vec::new() };
    let collaboration = Collaboration {
        common: common(Key::Collaboration(page), ""),
        participants: Vec::new(),
        flows: vec![MessageFlow {
            common: common(key(page, message), ""),
            source: key(page, pay),
            target: key(page, reply),
            message: Some(key(page, letter)),
        }],
        artifacts: Vec::new(),
        page_rows: Vec::new(),
    };
    let mut file = file_of(vec![Page {
        page,
        plane: Plane::Collaboration,
        collaboration: Some(collaboration),
        processes: vec![process],
        diagram: diagram("Page-1"),
        settings: Arc::default(),
    }]);
    file.messages = vec![common(key(page, letter), "Invoice")];
    let written = export(&mut s, file);
    let edge = written.block("BPMNEdge", flow);
    let target = format!("targetElement=\"event_1_{on_edge}_di\"");
    assert!(edge.contains(&target), "{target}: {edge}");
    let assoc = written.block("BPMNEdge", into);
    assert!(assoc.contains(&format!("targetElement=\"activity_1_{pay}_di\"")), "{assoc}");
    assert!(assoc.contains("diacraft:name=\"reads\""), "{assoc}");
    assert!(written.block("BPMNEdge", message).contains("messageVisibleKind=\"non_initiating\""), "{}", written.xml);
    assert!(!written.xml.contains(&format!("message_1_{letter}_di\"")), "an envelope has no shape: {}", written.xml);
}

#[test]
fn an_annotation_leader_is_an_edge_between_the_boxes() {
    let mut s = session();
    let note = rect(&mut s, 1.0, 8.0, 1.0, 0.5);
    let pay = rect(&mut s, 4.0, 8.0, 1.0, 0.75);
    let page = page_id(&s);
    let artifacts = vec![
        Artifact::Annotation { common: common(key(page, note), ""), text: text("Mind this") },
        Artifact::Association {
            common: common(Key::Leader { page, shape: note }, ""),
            source: key(page, note),
            target: key(page, pay),
            direction: Direction::None,
        },
    ];
    let content = Scope { nodes: vec![task(key(page, pay), "")], artifacts, ..Scope::default() };
    let written = export(&mut s, holding(page, content));
    assert_eq!(written.points(note), [(144.0, 288.0), (336.0, 288.0)]);
}

#[test]
fn a_pin_far_past_the_limit_is_refused_by_its_name() {
    let mut s = session();
    let pay = rect(&mut s, 3.0, 10.0, 1.0, 0.75);
    set(&mut s, pay, "PinX", "1000000000 in");
    let page = page_id(&s);
    let words = refusal(&mut s, holding(page, Scope { nodes: vec![task(key(page, pay), "")], ..Scope::default() }));
    assert!(words.contains("units from zero"), "{words}");
}

#[test]
fn a_width_that_is_no_number_gives_the_smallest_box() {
    for width in ["1/0", "SQRT(-1)"] {
        let mut s = session();
        let pay = rect(&mut s, 3.0, 10.0, 1.0, 0.75);
        hold_formula(&mut s, pay, "Width", width);
        let page = page_id(&s);
        let written = export(&mut s, holding(page, Scope { nodes: vec![task(key(page, pay), "")], ..Scope::default() }));
        assert_eq!(written.bounds(pay)[2], 1.0, "{width}");
        assert!(!written.xml.contains("NaN") && !written.xml.contains("=\"inf"), "{width}: {}", written.xml);
    }
}
