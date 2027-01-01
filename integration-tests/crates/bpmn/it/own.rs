//! What the reader learns for the writer: what a BPMN file says of itself that no shape shows, what DiaCraft's own namespace says in it, and what stands on its flows.

mod envelopes;
mod hostile;
mod ids;
mod looks;
mod on_flows;
mod open;
mod passed_over;
mod places;
mod rows;
mod scopes;
mod stacking;
mod tags;

use diacraft_bpmn::model::{Label, Link, Node, Page, Row};
use diacraft_bpmn::{Drawing, Error};

const HEAD: &str = r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:c="http://www.omg.org/spec/DD/20100524/DC" xmlns:i="http://www.omg.org/spec/DD/20100524/DI" xmlns:y="urn:app.diacraft:extension" xmlns:o="urn:other""#;

/// More than any file of these tests may take.
const ROOM: usize = 1 << 30;

/// A file with the attributes `more` on its root.
fn file_with(more: &str, body: &str) -> String {
    format!("{HEAD} {more}>{body}</definitions>")
}

fn file(body: &str) -> String {
    file_with("", body)
}

/// A file of one process `p`.
fn process(body: &str) -> String {
    file(&format!(r#"<process id="p">{body}</process>"#))
}

/// A diagram whose plane names `of`, with the attributes `more` on the plane.
fn diagram(of: &str, more: &str, body: &str) -> String {
    format!(r#"<d:BPMNDiagram id="dia"><d:BPMNPlane bpmnElement="{of}" {more}>{body}</d:BPMNPlane></d:BPMNDiagram>"#)
}

fn shape(of: &str, (x, y, width, height): (f64, f64, f64, f64)) -> String {
    format!(r#"<d:BPMNShape id="S_{of}" bpmnElement="{of}"><c:Bounds x="{x}" y="{y}" width="{width}" height="{height}"/></d:BPMNShape>"#)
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

fn node<'d>(drawing: &'d Drawing, id: &str) -> &'d Node {
    let mut nodes = drawing.pages.iter().flat_map(|page| &page.nodes);
    nodes.find(|node| node.label.id.as_ref() == id).unwrap_or_else(|| panic!("no shape {id}"))
}

fn link<'d>(drawing: &'d Drawing, id: &str) -> &'d Link {
    let mut links = drawing.pages.iter().flat_map(|page| &page.links);
    links.find(|link| link.label.id.as_ref() == id).unwrap_or_else(|| panic!("no connector {id}"))
}

/// The name and the value of each of `rows`.
fn said(rows: &[Row]) -> Vec<(&str, Option<&str>)> {
    rows.iter().map(|row| (row.name.as_ref(), row.value.as_deref())).collect()
}

fn said_of(label: &Label) -> Vec<(&str, Option<&str>)> {
    said(&label.rows)
}

/// The count and the cases of `class`.
fn noted<'d>(drawing: &'d Drawing, class: &str) -> (u64, Vec<&'d str>) {
    drawing.notes.get(class).map_or((0, Vec::new()), |noted| (noted.count, noted.cases.iter().map(String::as_str).collect()))
}

/// The classes of all that is told.
fn told(drawing: &Drawing) -> Vec<&str> {
    drawing.notes.iter().map(|(class, _)| class).collect()
}
