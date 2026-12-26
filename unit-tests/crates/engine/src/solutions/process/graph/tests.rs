//! A page read as a process, and what the tests of its parts share: a drawing made by the commands a person has, and cells written by hand for what no command writes.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Connect, Connects, Owner, RowKey};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use super::*;
use crate::Session;
use crate::draw::subprocess::SubProcessLink;
use crate::draw::{page_mut, shape_mut};

/// A session with a new drawing of one page, whose `ID` is 1.
pub(super) fn session() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    s
}

pub(super) fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

pub(super) fn id_at(told: &Value, key: &str) -> u32 {
    u32::try_from(told[key].as_u64().unwrap_or_else(|| panic!("no {key} in {told}"))).unwrap()
}

/// Drops the master `bpmn.<master>` at (`x`, `y`) in inches. → the `ID` of the shape.
pub(super) fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let master = format!("bpmn.{master}");
    id_at(&run(s, "shape.drop", json!({"master": master, "stencil": "bpmn", "page": 1, "x": x, "y": y})), "id")
}

pub(super) fn set_data(s: &mut Session, id: u32, row: &str, value: impl Into<Value>) {
    run(s, "shapedata.set", json!({"id": id, "row": row, "value": value.into()}));
}

/// Drops the flow `bpmn.<master>` and glues its begin to `from` and its end to `to`, also where BPMN forbids it: a file may hold such a flow.
pub(super) fn join(s: &mut Session, master: &str, from: u32, to: u32) -> u32 {
    let flow = drop_at(s, master, 1.0, 1.0);
    for (end, id) in [("begin", from), ("end", to)] {
        run(s, "connector.reconnect", json!({"id": flow, "end": end, "target": {"id": id}, "bpmn_check": false}));
    }
    flow
}

pub(super) fn graph_of(s: &Session) -> ProcessGraph {
    ProcessGraph::read(s.document().unwrap(), 1).unwrap()
}

/// The place of the element whose shape is `id`.
pub(super) fn at(graph: &ProcessGraph, id: u32) -> usize {
    graph.elements.iter().position(|element| element.shape == id).unwrap_or_else(|| panic!("{id} is no element of {:?}", graph.elements))
}

pub(super) fn element(graph: &ProcessGraph, id: u32) -> &Element {
    &graph.elements[at(graph, id)]
}

pub(super) fn flow(graph: &ProcessGraph, id: u32) -> &Connector {
    graph.flows.iter().find(|flow| flow.shape == id).unwrap_or_else(|| panic!("{id} is no flow of {:?}", graph.flows))
}

/// Writes a cell of the shape `id` of the page 1 as a file may hold it, asked of no command.
pub(super) fn put(doc: &mut Document, id: u32, addr: &CellAddr, cell: Cell) {
    let place = doc.find_shape(Owner::Page(1), id).unwrap().path;
    let shape = shape_mut(doc, 1, &place).unwrap();
    Arc::make_mut(&mut shape.sheet).set_cell(addr, cell).unwrap();
}

/// The value cell of the Shape Data row `row`.
pub(super) fn data(row: &str) -> CellAddr {
    CellAddr::in_row("Property", None, RowKey::name(row), "Value")
}

pub(super) fn text(value: &str) -> Cell {
    Cell::constant(diacraft_doc::Value::from_text(value))
}

/// Puts `row` before or after the `Connect` rows of the page 1.
pub(super) fn put_connect(doc: &mut Document, row: Connect, is_first: bool) {
    let page = page_mut(doc, 1).unwrap();
    let mut rows: Vec<Connect> = page.connects.iter().cloned().collect();
    rows.insert(if is_first { 0 } else { rows.len() }, row);
    page.connects = Connects::from_vec(rows);
}

pub(super) fn connect(from: u32, from_cell: &str, to: u32, to_cell: &str) -> Connect {
    Connect { from_sheet: from, from_cell: Some(Arc::from(from_cell)), to_sheet: to, to_cell: Some(Arc::from(to_cell)), ..Connect::default() }
}

/// A task without a master, as a file of another program may hold it.
fn bare_task(id: u32) -> ShapeBuilder {
    ShapeBuilder::new(id).row_cell("Property", None, RowKey::name("BpmnElementType"), "Value", "Sub-Process").row_cell(
        "User",
        None,
        RowKey::name("msvShapeCategories"),
        "Value",
        "Task",
    )
}

/// A sequence flow without a master.
fn bare_flow(id: u32) -> ShapeBuilder {
    ["BeginX", "BeginY", "EndX", "EndY"].iter().fold(ShapeBuilder::new(id), |shape, cell| shape.cell(cell, "1")).row_cell(
        "Property",
        None,
        RowKey::name("BpmnConnectingObjectType"),
        "Value",
        "Sequence Flow",
    )
}

fn page_of(shapes: impl Iterator<Item = ShapeBuilder>) -> Document {
    DocBuilder::new().page(1, shapes.fold(PageBuilder::new(), PageBuilder::shape)).build()
}

#[test]
fn a_page_gives_its_elements_and_flows_in_its_own_order_with_the_flows_of_each_element() {
    let mut s = session();
    let (start, task, end) = (drop_at(&mut s, "start-event", 1.0, 5.0), drop_at(&mut s, "task", 3.0, 5.0), drop_at(&mut s, "end-event", 5.0, 5.0));
    let (first, second) = (join(&mut s, "sequence-flow", start, task), join(&mut s, "sequence-flow", task, end));
    let graph = graph_of(&s);
    assert_eq!(graph.elements.iter().map(|element| element.shape).collect::<Vec<_>>(), [start, task, end]);
    assert_eq!(graph.flows.iter().map(|flow| flow.shape).collect::<Vec<_>>(), [first, second]);
    assert_eq!([start, task, end].map(|id| graph.outgoing(at(&graph, id))), [&[0][..], &[1], &[]]);
    assert!(graph.outgoing(99).is_empty(), "an element that is not there has no flows");
    assert_eq!((graph.pools.len(), graph.lanes.len(), graph.plain_lines), (0, 0, 0));
}

#[test]
fn an_empty_page_is_an_empty_process_and_a_page_that_is_not_there_is_refused_in_words() {
    let s = session();
    let graph = graph_of(&s);
    assert!(graph.elements.is_empty() && graph.flows.is_empty() && graph.pools.is_empty() && graph.in_flow_order().is_empty());
    let refused = ProcessGraph::read(s.document().unwrap(), 7).unwrap_err();
    assert_eq!(refused.message, "There is no page 7.");
}

#[test]
fn a_name_is_the_text_shown_then_the_name_row_then_nothing() {
    let mut s = session();
    let (shown, named, none) = (drop_at(&mut s, "task", 1.0, 5.0), drop_at(&mut s, "task", 3.0, 5.0), drop_at(&mut s, "start-event", 5.0, 5.0));
    run(&mut s, "shape.set_text", json!({"id": shown, "text": "  Check\nthe order "}));
    let mut doc = s.document().unwrap().clone();
    for id in [shown, named] {
        put(&mut doc, id, &data("BpmnName"), text("By its row"));
    }
    let graph = ProcessGraph::read(&doc, 1).unwrap();
    assert_eq!([shown, named, none].map(|id| element(&graph, id).name.as_str()), ["Check the order", "By its row", ""]);
}

#[test]
fn a_name_has_at_most_255_characters() {
    let mut s = session();
    let task = drop_at(&mut s, "task", 1.0, 5.0);
    run(&mut s, "shape.set_text", json!({"id": task, "text": "é".repeat(400)}));
    assert_eq!(element(&graph_of(&s), task).name, "é".repeat(255));
}

#[test]
fn an_element_tells_the_page_it_leads_to_or_that_its_link_leads_to_none() {
    let mut s = session();
    let two = id_at(&run(&mut s, "page.add", json!({"name": "Two"})), "id");
    let [page, document, missing, web, none, member, other] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0].map(|x| drop_at(&mut s, "sub-process", x, 5.0));
    for (id, link) in [
        (page, json!({"sub_address": "Two"})),
        (document, json!({"address": "orders.vsdx"})),
        (missing, json!({"sub_address": "Gone"})),
        (web, json!({"address": "https://example.com/"})),
        (member, json!({"sub_address": "Two"})),
    ] {
        run(&mut s, "hyperlink.add", json!({"ids": [id], "links": [link]}));
    }
    run(&mut s, "shape.group", json!({"ids": [member, other]}));
    let graph = graph_of(&s);
    let led = |id: u32| element(&graph, id).subprocess;
    assert_eq!([page, document, missing].map(led), [SubProcessLink::Page(two), SubProcessLink::Document, SubProcessLink::Missing]);
    assert_eq!([web, none, member].map(led), [SubProcessLink::None; 3], "a web page, no link, and a member of a group");
}

#[test]
fn a_link_to_the_page_above_is_a_way_back_and_no_sub_process_page() {
    let mut s = session();
    let two = id_at(&run(&mut s, "page.add", json!({"name": "Two"})), "id");
    let down = drop_at(&mut s, "sub-process", 3.0, 5.0);
    let back = id_at(&run(&mut s, "shape.drop", json!({"master": "bpmn.task", "stencil": "bpmn", "page": two, "x": 3.0, "y": 5.0})), "id");
    for (page, id, to) in [(1, down, "Two"), (two, back, "Page-1")] {
        run(&mut s, "hyperlink.add", json!({"page": page, "ids": [id], "links": [{"sub_address": to}]}));
    }
    let doc = s.document().unwrap();
    let led = |page: u32| ProcessGraph::read(doc, page).unwrap().elements[0].subprocess;
    assert_eq!([led(1), led(two)], [SubProcessLink::Page(two), SubProcessLink::None]);
}

#[test]
fn a_page_may_have_5_000_elements_and_no_more() {
    let doc = page_of((1..=5_000).map(bare_task));
    assert_eq!(ProcessGraph::read(&doc, 1).unwrap().elements.len(), 5_000);
    let refused = ProcessGraph::read(&page_of((1..=5_001).map(bare_task)), 1).unwrap_err();
    assert_eq!(refused.message, "This page has more than 5,000 BPMN elements.");
}

#[test]
fn a_page_may_have_8_000_flows_and_no_more() {
    let doc = page_of((1..=8_000).map(bare_flow));
    assert_eq!(ProcessGraph::read(&doc, 1).unwrap().flows.len(), 8_000);
    let refused = ProcessGraph::read(&page_of((1..=8_001).map(bare_flow)), 1).unwrap_err();
    assert_eq!(refused.message, "This page has more than 8,000 BPMN flows.");
}

/// The page of a flow from task 1 to task 2, whose two `Connect` rows stand after `before` rows of other lines.
fn after_other_rows(before: u32) -> Document {
    let mut doc = page_of([bare_task(1), bare_task(2), bare_flow(3)].into_iter());
    let others = (0..before).map(|row| connect(10 + row, "BeginX", 1, "PinX"));
    let own = [connect(3, "BeginX", 1, "PinX"), connect(3, "EndX", 2, "PinX")];
    page_mut(&mut doc, 1).unwrap().connects = Connects::from_vec(others.chain(own).collect());
    doc
}

#[test]
fn each_of_the_first_200_000_connect_rows_is_read_once_and_none_after_them() {
    for (before, read) in [(998, 1_000), (199_998, 200_000), (199_999, 200_000), (250_000, 200_000)] {
        let doc = after_other_rows(before);
        crate::tally::draw::reset();
        let graph = ProcessGraph::read(&doc, 1).unwrap();
        assert_eq!(crate::tally::draw::connect_rows_read(), read, "{before} rows before those of the flow");
        let reached = |element: usize| Some(Reached { element: Some(element), shape: if element == 0 { 1 } else { 2 } });
        let flow = &graph.flows[0];
        let wanted = match before {
            998 | 199_998 => (reached(0), reached(1)),
            199_999 => (reached(0), None),
            _ => (None, None),
        };
        assert_eq!((flow.from, flow.to), wanted, "{before} rows before those of the flow");
    }
}

/// Every way in which four flows begin at one of three elements, at none or at one that is not there: 625. Each flow stands once, in the list of its element, and each list is in the order of the flows.
#[test]
fn every_flow_is_counted_once_at_the_element_it_begins_at() {
    let places = [None, Some(0), Some(1), Some(2), Some(3)];
    for number in 0..places.len().pow(4) {
        let begins: Vec<Option<usize>> = (0..4).map(|flow| places[number / places.len().pow(flow) % places.len()]).collect();
        let expected: Vec<Vec<usize>> = (0..3).map(|element| (0..4).filter(|flow| begins[*flow] == Some(element)).collect()).collect();
        assert_eq!(by_begin(3, begins.iter().copied()), expected, "{begins:?}");
    }
    assert_eq!(by_begin(0, [Some(0), None].into_iter()), Vec::<Vec<usize>>::new(), "a page with no element");
}
