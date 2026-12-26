//! What the reader finds of the standard's own technical details in a BPMN file, what holds them and what is said of them.

mod each;
mod left;
mod roots;
mod vectors;

use diacraft_bpmn::Drawing;
use diacraft_bpmn::model::{Link, NamedRoot, Node, Of, Page, Part, RootRef, Settings};
use diacraft_bpmn::notes::class;
use diacraft_container::xml::{El, Node as Xml};

const HEAD: &str = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:c="http://www.omg.org/spec/DD/20100524/DC" xmlns:i="http://www.omg.org/spec/DD/20100524/DI" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:xsd="http://www.w3.org/2001/XMLSchema" xmlns:t="urn:t" xmlns:o="urn:other" targetNamespace="urn:t""#;

/// The declaration that every element of a detail carries.
const BY: &str = r#"xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL""#;

/// More than any file of these tests may take.
const ROOM: usize = 1 << 30;

/// A file with the attributes `more` on its root.
fn file_with(more: &str, body: &str) -> String {
    format!("{HEAD} {more}>{body}</definitions>")
}

fn file(body: &str) -> String {
    file_with("", body)
}

/// A file of one process `p` and no diagram.
fn process(body: &str) -> String {
    file(&format!(r#"<process id="p">{body}</process>"#))
}

/// A diagram called `name` of the element `of`, which shows the elements `shown`.
fn diagram(name: &str, of: &str, shown: &[&str]) -> String {
    let shape = |id: &&str| format!(r#"<d:BPMNShape id="S_{id}" bpmnElement="{id}"><c:Bounds x="0" y="0" width="90" height="50"/></d:BPMNShape>"#);
    let shapes: String = shown.iter().map(shape).collect();
    format!(r#"<d:BPMNDiagram id="D_{of}" name="{name}"><d:BPMNPlane id="P_{of}" bpmnElement="{of}">{shapes}</d:BPMNPlane></d:BPMNDiagram>"#)
}

fn read(file: &str) -> Drawing {
    diacraft_bpmn::read(file.as_bytes(), ROOM).unwrap_or_else(|error| panic!("{error}"))
}

fn only(drawing: &Drawing) -> &Page {
    assert_eq!(drawing.pages.len(), 1);
    &drawing.pages[0]
}

fn node<'d>(drawing: &'d Drawing, id: &str) -> &'d Node {
    let mut nodes = drawing.pages.iter().flat_map(|page| &page.nodes);
    nodes.find(|node| node.label.id.as_ref() == id).unwrap_or_else(|| panic!("no shape {id}"))
}

fn link<'d>(drawing: &'d Drawing, id: &str) -> &'d Link {
    let mut links = drawing.pages.iter().flat_map(|page| &page.links);
    links.find(|link| link.label.id.as_ref() == id).unwrap_or_else(|| panic!("no connector {id}"))
}

/// The part `of` of `settings`.
fn part(settings: &Settings, of: Of) -> Option<&Part> {
    settings.parts.iter().find(|part| part.of == of)
}

/// The details of the part `of` of `settings`, as they would be written. Empty when it has none.
fn details(settings: &Settings, of: Of) -> String {
    part(settings, of).and_then(|part| part.details.as_ref()).map(written).unwrap_or_default()
}

/// The names of the details of the part `of` of `settings`: its attributes, and then its children.
fn names(settings: &Settings, of: Of) -> Vec<String> {
    let Some(details) = part(settings, of).and_then(|part| part.details.as_ref()) else { return Vec::new() };
    let attributes = details.attrs.iter().map(|(name, _)| name.as_str()).filter(|name| !name.starts_with("xmlns"));
    attributes.chain(details.elements().map(|child| child.name.strip_prefix("bpmn:").unwrap())).map(str::to_owned).collect()
}

/// The words that a part says beside its details: what it was, and what the drawing gave for a name.
fn beside(settings: &Settings, of: Of) -> (Option<&str>, Option<&str>) {
    part(settings, of).map_or((None, None), |part| (part.was.as_deref(), part.beside.as_deref()))
}

/// `el` as text.
fn written(el: &El) -> String {
    let attributes: String = el.attrs.iter().map(|(name, value)| format!(r#" {name}="{value}""#)).collect();
    let inside: String = el
        .children
        .iter()
        .map(|child| match child {
            Xml::El(el) => written(el),
            Xml::Text(text) | Xml::CData(text) => text.clone(),
            Xml::Comment(text) => format!("<!--{text}-->"),
            Xml::Pi { target, .. } => format!("<?{target}?>"),
        })
        .collect();
    if inside.is_empty() { format!("<{}{attributes}/>", el.name) } else { format!("<{0}{attributes}>{inside}</{0}>", el.name) }
}

/// The ids that `settings` names root elements by, each with the place of the element.
fn named(settings: &Settings) -> Vec<(&str, usize)> {
    let place = |named: &NamedRoot| if let RootRef::Place(place) = named.root { place } else { panic!("{} has a key", named.id) };
    settings.names.iter().map(|named| (named.id.as_ref(), place(named))).collect()
}

/// The ids of the root elements of `drawing`, each with whether it is the document's.
fn roots(drawing: &Drawing) -> Vec<(&str, bool)> {
    drawing.roots.iter().map(|root| (root.id.as_ref(), root.is_of_document)).collect()
}

/// The count and the cases of `class`.
fn noted<'d>(drawing: &'d Drawing, class: &str) -> (u64, Vec<&'d str>) {
    drawing.notes.get(class).map_or((0, Vec::new()), |noted| (noted.count, noted.cases.iter().map(String::as_str).collect()))
}

/// How many details are kept. No case is ever told of one.
fn kept(drawing: &Drawing) -> u64 {
    let (count, cases) = noted(drawing, class::DETAILS_KEPT);
    assert_eq!(cases, Vec::<&str>::new());
    count
}

/// The classes of all that is told, but for how the file was laid out and which units it has.
fn told(drawing: &Drawing) -> Vec<&str> {
    drawing.notes.iter().map(|(class, _)| class).filter(|class| ![class::LAYOUT_MADE, class::UNITS_USED].contains(class)).collect()
}

/// Every word of every note.
fn all_words(drawing: &Drawing) -> String {
    drawing.notes.iter().map(|(class, noted)| format!("{class} {} {:?}\n", noted.count, noted.cases)).collect()
}

/// A `documentation` of white space alone says nothing. It is no detail, and nothing is said to be lost of it, whatever else stands on its element.
#[test]
fn notes_of_white_space_alone_are_none_whatever_stands_beside_them() {
    // The notes of the file itself, of a process that a pool shows, of a lane of lanes and of a collaboration that no page shows.
    let of = |words: &str, marks: &str| {
        let notes = format!("<documentation>{words}</documentation>");
        let lanes =
            format!(r#"<laneSet><lane id="L">{notes}<childLaneSet><lane id="M"><flowNodeRef>T</flowNodeRef></lane></childLaneSet></lane></laneSet>"#);
        let shown = r#"<collaboration id="C"><participant id="O" processRef="p"/></collaboration>"#;
        let hidden = format!(r#"<collaboration id="Q" {marks}>{notes}</collaboration>"#);
        let process = format!(r#"<process id="p" {marks}>{notes}{lanes}<task id="T"/></process>"#);
        file(&format!("{notes}{shown}{hidden}{process}{}", diagram("n", "C", &["O", "M", "T"])))
    };
    for marks in ["", r#"o:x="1""#] {
        let blank = of(" ", marks);
        assert_eq!(noted(&read(&blank), class::NOT_CARRIED), (0, Vec::new()), "{blank}");
    }
    // Words that no shape, page or detail holds are still said to be lost.
    let words = of("why", "");
    let drawing = read(&words);
    let (_, cases) = noted(&drawing, class::NOT_CARRIED);
    assert!(cases.contains(&"L: documentation") && cases.contains(&"Q: documentation"), "{cases:?}\n{words}");
}
