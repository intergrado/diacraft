//! What the reader takes of the simulation data in a BPMN file, and what it says of the rest.

mod limits;
mod names;
mod places;

use diacraft_bpmn::notes::class;
use diacraft_bpmn::{Drawing, Error};
use diacraft_container::xml::{El, Node, parse};

const V2: &str = "http://www.bpsim.org/schemas/2.0";
const V1: &str = "http://www.bpsim.org/schemas/1.0";

const HEAD: &str = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:sim="http://www.bpsim.org/schemas/2.0" xmlns:acme="urn:example:acme" xmlns:t="urn:t" xmlns:other="urn:other" targetNamespace="urn:t">"#;

/// The process that the files of these tests have: two tasks, a flow between them, and a resource that works on the first.
const PROCESS: &str = r#"<resource id="c" name="Clerk"/><process id="p"><laneSet><lane id="lane"><flowNodeRef>a</flowNodeRef><flowNodeRef>b</flowNodeRef></lane></laneSet><task id="a"><performer id="perf"><resourceRef>c</resourceRef></performer></task><task id="b"/><sequenceFlow id="f" sourceRef="a" targetRef="b"/></process>"#;

/// More than any file of these tests may take.
const ROOM: usize = 1 << 30;

fn file(body: &str) -> String {
    format!("{HEAD}{body}</definitions>")
}

fn read(text: &str) -> Drawing {
    try_read(text, ROOM).unwrap_or_else(|error| panic!("{error}"))
}

fn try_read(text: &str, room: usize) -> Result<Drawing, Error> {
    diacraft_bpmn::read(text.as_bytes(), room)
}

/// A `relationship` of the type `kind` with `data` in it.
fn relationship(kind: &str, data: &str) -> String {
    format!(r#"<relationship type="{kind}"><extensionElements>{data}</extensionElements><source>p</source><target>p</target></relationship>"#)
}

/// The process of these tests and `data` where tools put it.
fn with_data(data: &str) -> String {
    file(&format!("{PROCESS}{}", relationship("BPSimData", data)))
}

/// Data with one scenario called `id` that has `entries`.
fn data(id: &str, entries: &str) -> String {
    format!(r#"<sim:BPSimData><sim:Scenario id="{id}">{entries}</sim:Scenario></sim:BPSimData>"#)
}

fn entry(of: &str) -> String {
    format!(r#"<sim:ElementParameters elementRef="{of}"/>"#)
}

/// The ids of the scenarios of each data that was taken.
fn scenarios(drawing: &Drawing) -> Vec<Vec<&str>> {
    drawing.simulation.data.iter().map(|data| data.elements().filter_map(|scenario| scenario.attr("id")).collect()).collect()
}

/// The count and the cases of `class`.
fn noted(drawing: &Drawing, class: &str) -> (u64, Vec<String>) {
    drawing.notes.get(class).map_or((0, Vec::new()), |noted| (noted.count, noted.cases.clone()))
}

/// The classes told of a file but those of its layout, and that of the technical details that are kept, which are no loss: the performer of these tests is one.
fn told(drawing: &Drawing) -> Vec<&'static str> {
    let made = [class::LAYOUT_MADE, class::POOL_ADDED, class::DETAILS_KEPT];
    drawing.notes.iter().map(|(class, _)| class).filter(|class| !made.contains(class)).collect()
}

/// The element that `text` is.
fn element(text: &str) -> El {
    parse(text.as_bytes()).unwrap()
}

/// How many nodes stand in `el`, itself among them.
fn size(el: &El) -> usize {
    1 + el.children.iter().map(|node| if let Node::El(el) = node { size(el) } else { 1 }).sum::<usize>()
}
