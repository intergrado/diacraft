//! Drawings with a simulation, for the tests of what reads it and of what makes it follow the drawing.

use std::sync::Arc;

use diacraft_bpmn::model::{Condition, Gateway, LinkKind, Position, Repeats, Task, Trigger};
use diacraft_container::xml::{parse, write_element};
use diacraft_doc::{Cell, CellAddr, Document, RowKey, Value};
use diacraft_sheetxml::passthrough::{raw_element, to_tree};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value as Json, json};

use crate::Session;
use crate::draw::subprocess::SubProcessLink;
use crate::solutions::process::graph::{Boundary, Connector, Element, ElementKind, OddKinds, ProcessGraph, Reached};

pub(super) const START: ElementKind = ElementKind::Event { position: Position::Start, trigger: Trigger::None };
pub(super) const END: ElementKind = ElementKind::Event { position: Position::End, trigger: Trigger::None };
pub(super) const TASK: ElementKind = ElementKind::Task { task: Task::Plain, repeats: Repeats::No, for_compensation: false };
pub(super) const GATEWAY: ElementKind = ElementKind::Gateway { gateway: Gateway::Exclusive, has_marker: false };
pub(super) const EXPANDED: ElementKind = sub_process(true, Boundary::Default);
pub(super) const COLLAPSED: ElementKind = sub_process(false, Boundary::Default);
pub(super) const CALL: ElementKind = sub_process(true, Boundary::Call);
pub(super) const SEQUENCE: LinkKind = LinkKind::Sequence(Condition::None);

/// Two resources by the rows of the document's sheet.
const RESOURCES: [(&str, &str); 4] =
    [("BpmnResources", "Clerk;Finance"), ("BpmnResource_1", "Clerk"), ("BpmnResource_1_Kind", "Role"), ("BpmnResource_2", "Finance")];

const fn sub_process(is_expanded: bool, boundary: Boundary) -> ElementKind {
    ElementKind::SubProcess { is_expanded, boundary, repeats: Repeats::No, for_compensation: false, is_transaction: false, is_ad_hoc: false }
}

/// An entry of `element` with a cost of 1.
pub(super) fn cost(element: &str) -> String {
    format!(
        r#"<bpsim:ElementParameters elementRef="{element}"><bpsim:CostParameters><bpsim:FixedCost><bpsim:NumericParameter value="1"/></bpsim:FixedCost></bpsim:CostParameters></bpsim:ElementParameters>"#
    )
}

/// An entry of the role `element` with the selection `expression`.
pub(super) fn role(element: &str, expression: &str) -> String {
    format!(
        r#"<bpsim:ElementParameters elementRef="{element}"><bpsim:ResourceParameters><bpsim:Selection><bpsim:ExpressionParameter value="{expression}"/></bpsim:Selection></bpsim:ResourceParameters></bpsim:ElementParameters>"#
    )
}

/// A simulation of the scenarios `scenarios`, each the entries that it holds. They are called S1, S2 and so on.
pub(super) fn simulation(scenarios: &[String]) -> String {
    let scenario = |(at, entries): (usize, &String)| format!(r#"<bpsim:Scenario id="S{}">{entries}</bpsim:Scenario>"#, at + 1);
    let scenarios: String = scenarios.iter().enumerate().map(scenario).collect();
    format!(r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0">{scenarios}</bpsim:BPSimData>"#)
}

/// The text of DiaCraft's data in a drawing whose `simulation` element holds `inside`, in the version `version`.
pub(super) fn data(version: &str, inside: &str) -> String {
    format!(r#"<dc:Data xmlns:dc="urn:app.diacraft:extension" dc:version="{version}"><dc:simulation>{inside}</dc:simulation></dc:Data>"#)
}

/// `doc` with DiaCraft's data as the text `data` has it.
pub(super) fn with(mut doc: Document, data: &str) -> Document {
    doc.diacraft = Some(Arc::new(raw_element(&parse(data.as_bytes()).unwrap())));
    doc
}

/// DiaCraft's data in `doc` as text, empty for none.
pub(super) fn text(doc: &Document) -> String {
    let mut out = Vec::new();
    if let Some(data) = &doc.diacraft {
        write_element(&mut out, &to_tree(data)).unwrap();
    }
    String::from_utf8(out).unwrap()
}

/// Page 0 with the shapes 1 and 2 and the group 3, which holds shape 4, page 5 with the shape 2, and the resources 1 and 2.
pub(super) fn drawing() -> Document {
    let shape = ShapeBuilder::new;
    let first = PageBuilder::new().shape(shape(1)).shape(shape(2)).shape(shape(3).group().child(shape(4)));
    let mut doc = DocBuilder::new().page(0, first).page(5, PageBuilder::new().shape(shape(2))).build();
    let sheet = Arc::make_mut(&mut doc.sheet);
    for (row, value) in RESOURCES {
        sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), Cell::constant(Value::from_text(value))).unwrap();
    }
    doc
}

/// [`drawing`] with one scenario that holds `entries`.
pub(super) fn with_entries(entries: &[String]) -> Document {
    with(drawing(), &data("1", &simulation(&[entries.concat()])))
}

/// A session with a new drawing of one page, whose `ID` is 1.
pub(super) fn session() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    s
}

pub(super) fn run(s: &mut Session, command: &str, params: Json) -> Json {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

/// Drops the master `bpmn.<master>` at (`x`, `y`) in inches on the page `page`. → the `ID` of the shape.
pub(super) fn drop_on(s: &mut Session, page: u32, master: &str, x: f64, y: f64) -> u32 {
    let told = run(s, "shape.drop", json!({"master": format!("bpmn.{master}"), "stencil": "bpmn", "page": page, "x": x, "y": y}));
    u32::try_from(told["id"].as_u64().unwrap()).unwrap()
}

/// Drops a sequence flow on the page 1 and glues its begin to `from` and its end to `to`. → its `ID`.
pub(super) fn join(s: &mut Session, from: u32, to: u32) -> u32 {
    let flow = drop_on(s, 1, "sequence-flow", 1.0, 1.0);
    for (end, id) in [("begin", from), ("end", to)] {
        run(s, "connector.reconnect", json!({"id": flow, "end": end, "target": {"id": id}}));
    }
    flow
}

/// An element that stands alone on its page.
pub(super) fn element(shape: u32, kind: ElementKind, name: &str) -> Element {
    Element {
        shape,
        kind,
        name: name.to_owned(),
        pool: None,
        lane: None,
        scope: None,
        attached_to: None,
        subprocess: SubProcessLink::None,
        is_member: false,
        instantiates: false,
        odd_words: false,
        odd_kinds: OddKinds::default(),
    }
}

/// A flow between the elements at two places, `None` for a loose end.
pub(super) fn connector(shape: u32, kind: LinkKind, from: Option<usize>, to: Option<usize>) -> Connector {
    let end = |element: usize| Reached { element: Some(element), shape: 0 };
    Connector { shape, kind, name: String::new(), from: from.map(end), to: to.map(end), odd_words: false }
}

/// The page 1 with `elements` and `flows`.
pub(super) fn graph(elements: Vec<Element>, flows: Vec<Connector>) -> ProcessGraph {
    let mut graph = ProcessGraph::default();
    graph.page = 1;
    graph.elements = elements;
    graph.flows = flows;
    graph
}
