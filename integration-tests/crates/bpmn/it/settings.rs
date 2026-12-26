//! What the reader finds of other programs' settings in a BPMN file, what holds them and what is said of them.

mod alone;
mod holders;
mod left;
mod limits;
mod named;
mod vectors;

use diacraft_bpmn::model::{Link, Node, Of, Page, Part, Settings};
use diacraft_bpmn::notes::class;
use diacraft_bpmn::{Drawing, Error};
use diacraft_container::xml::parse;

const HEAD: &str = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:c="http://www.omg.org/spec/DD/20100524/DC" xmlns:i="http://www.omg.org/spec/DD/20100524/DI" xmlns:acme="urn:example:acme" xmlns:beta="urn:example:beta""#;

const ACME: &str = "urn:example:acme";
const BETA: &str = "urn:example:beta";

/// The declaration that a setting of the first program carries.
const BY: &str = r#"xmlns:acme="urn:example:acme""#;

/// The four classes that say something of settings.
const CLASSES: [&str; 4] = [class::SETTINGS_KEPT, class::EXTENSION_IGNORED, class::SETTINGS_TOO_LARGE, class::SETTINGS_NAMES];

/// More than any file of these tests may take.
const ROOM: usize = 1 << 30;

/// A file with the attributes `more` on its root.
fn file_with(more: &str, body: &str) -> String {
    format!("{HEAD} {more}>{body}</definitions>")
}

fn file(body: &str) -> String {
    file_with("", body)
}

/// A file of one process `P` and no diagram.
fn process(body: &str) -> String {
    file(&format!(r#"<process id="P">{body}</process>"#))
}

/// A file of one process `P` and a diagram of it that holds `figures`.
fn drawn(body: &str, figures: &str) -> String {
    file(&format!(r#"<process id="P">{body}</process>{}"#, diagram("P", figures)))
}

fn diagram(of: &str, figures: &str) -> String {
    format!(r#"<d:BPMNDiagram id="Dia"><d:BPMNPlane id="Pla" bpmnElement="{of}">{figures}</d:BPMNPlane></d:BPMNDiagram>"#)
}

/// The shape of `of` with the attributes `more`, and `inside` before its box.
fn shape_with(of: &str, more: &str, inside: &str) -> String {
    format!(r#"<d:BPMNShape id="{of}_1" bpmnElement="{of}" {more}>{inside}<c:Bounds x="0" y="0" width="90" height="50"/></d:BPMNShape>"#)
}

fn shape(of: &str) -> String {
    shape_with(of, "", "")
}

/// The edge of `of` with the attributes `more`, and `inside` before its points.
fn edge_with(of: &str, more: &str, inside: &str) -> String {
    format!(r#"<d:BPMNEdge id="{of}_1" bpmnElement="{of}" {more}>{inside}<i:waypoint x="0" y="0"/><i:waypoint x="90" y="90"/></d:BPMNEdge>"#)
}

/// The element `name` of the model with the attributes `more`, an attribute and an element of the first program that say `word`, and `inside` after them.
fn marked(name: &str, more: &str, word: &str, inside: &str) -> String {
    format!(r#"<{name} {more} acme:at="{word}"><extensionElements><acme:in of="{word}"/></extensionElements>{inside}</{name}>"#)
}

/// The attribute and the element of a figure that say `word`, for `shape_with` and `edge_with`.
fn marks(word: &str) -> [String; 2] {
    [format!(r#"acme:at="{word}""#), format!(r#"<i:extension><acme:in of="{word}"/></i:extension>"#)]
}

/// The label of a figure, with an attribute and an element that say `word`.
fn label(word: &str) -> String {
    let [more, inside] = marks(word);
    format!("<d:BPMNLabel {more}>{inside}</d:BPMNLabel>")
}

/// The part whose attributes are `attributes` and whose content is `content`, both as they stand alone.
fn part(of: Of, attributes: &str, content: &str) -> Part {
    let root = parse(format!("<x {attributes}>{content}</x>").as_bytes()).unwrap();
    Part { attributes: root.attrs, content: root.children, ..Part::new(of) }
}

/// The part that an attribute saying `word` makes.
fn attribute(of: Of, word: &str) -> Part {
    part(of, &format!(r#"{BY} acme:at="{word}""#), "")
}

/// The part that `marked` and `marks` make.
fn both(of: Of, word: &str) -> Part {
    part(of, &format!(r#"{BY} acme:at="{word}""#), &format!(r#"<acme:in {BY} of="{word}"/>"#))
}

/// `part`, which is what the element called `was` has, with the technical details `details` beside its settings.
fn detailed(part: Part, was: &str, details: &str) -> Part {
    Part { details: Some(parse(details.as_bytes()).unwrap()), was: Some(was.into()), ..part }
}

fn settings(parts: impl IntoIterator<Item = Part>) -> Settings {
    Settings { parts: parts.into_iter().collect(), ..Settings::default() }
}

fn try_read(file: &str) -> Result<Drawing, Error> {
    diacraft_bpmn::read(file.as_bytes(), ROOM)
}

fn read(file: &str) -> Drawing {
    try_read(file).unwrap_or_else(|error| panic!("{error}"))
}

fn only(drawing: &Drawing) -> &Page {
    assert_eq!(drawing.pages.len(), 1);
    &drawing.pages[0]
}

fn node<'d>(page: &'d Page, id: &str) -> &'d Node {
    page.nodes.iter().find(|node| node.label.id.as_ref() == id).unwrap_or_else(|| panic!("no shape {id}"))
}

fn link<'d>(page: &'d Page, id: &str) -> &'d Link {
    page.links.iter().find(|link| link.label.id.as_ref() == id).unwrap_or_else(|| panic!("no connector {id}"))
}

/// What is said of the settings of other programs: each class with its count and its cases.
fn said(drawing: &Drawing) -> Vec<(&'static str, u64, Vec<&str>)> {
    let noted = |class: &'static str| drawing.notes.get(class).map(|noted| (class, noted.count, noted.cases.iter().map(String::as_str).collect()));
    CLASSES.into_iter().filter_map(noted).collect()
}
