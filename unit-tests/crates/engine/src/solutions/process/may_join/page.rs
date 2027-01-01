//! A BPMN page made by the commands that a person has, for the tests of what a flow may join.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Connect, Connects, Document, Owner, RowKey, Value as Held};
use serde_json::{Value, json};

use super::super::{FlowKind, Joined, may_join};
use crate::Session;
use crate::draw::{page_mut, shape_mut};
use crate::solutions::process::graph::ProcessGraph;

/// A drawing of one page, whose `ID` is 1.
pub(super) struct Page {
    pub(super) s: Session,
}

impl Page {
    pub(super) fn new() -> Page {
        let mut page = Page { s: Session::isolated() };
        page.run("file.new", json!({}));
        page
    }

    pub(super) fn run(&mut self, command: &str, params: Value) -> Value {
        self.s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
    }

    /// Drops the master `bpmn.<master>` at (`x`, `y`) in inches. → the `ID` of the shape.
    pub(super) fn put(&mut self, master: &str, x: f64, y: f64) -> u32 {
        let master = format!("bpmn.{master}");
        id(&self.run("shape.drop", json!({"master": master, "stencil": "bpmn", "page": 1, "x": x, "y": y}))["id"])
    }

    /// Drops the master and writes the rows `rows` of its Shape Data, one after the other.
    pub(super) fn put_with(&mut self, master: &str, x: f64, y: f64, rows: &[(&str, Value)]) -> u32 {
        let shape = self.put(master, x, y);
        for (row, value) in rows {
            self.say(shape, row, value.clone());
        }
        shape
    }

    pub(super) fn say(&mut self, shape: u32, row: &str, value: impl Into<Value>) {
        let value: Value = value.into();
        self.run("shapedata.set", json!({"id": shape, "row": row, "value": value}));
    }

    pub(super) fn put_in(&mut self, shape: u32, container: u32) {
        self.run("container.add_member", json!({"ids": [shape], "container": container}));
    }

    pub(super) fn put_on_edge(&mut self, event: u32, sub_process: u32, edge: &str) {
        self.run("container.attach_edge", json!({"id": event, "container": sub_process, "edge": edge}));
    }

    /// Drops a pool of one lane with its middle at `y`. → its frame and its lane.
    pub(super) fn put_pool(&mut self, y: f64) -> [u32; 2] {
        let frame = self.put("pool", 5.0, y);
        let told = self.run("swimlane.info", json!({"page": 1}));
        let of_frame = told["structures"].as_array().unwrap().iter().find(|structure| structure["frame"] == frame).unwrap();
        [frame, id(&of_frame["lanes"][0]["id"])]
    }

    /// Drops the flow `bpmn.<master>` and glues its begin to `from` and its end to `to`.
    pub(super) fn join(&mut self, master: &str, from: u32, to: u32) -> u32 {
        let flow = self.put(master, 1.0, 1.0);
        for (end, shape) in [("begin", from), ("end", to)] {
            self.run("connector.reconnect", json!({"id": flow, "end": end, "target": {"id": shape}}));
        }
        flow
    }

    pub(super) fn graph(&self) -> ProcessGraph {
        self.graph_after(|_| {})
    }

    /// The page read after `change`, which writes what a file may hold and no command does.
    pub(super) fn graph_after(&self, change: impl FnOnce(&mut Document)) -> ProcessGraph {
        let mut doc = self.s.document().unwrap().clone();
        change(&mut doc);
        ProcessGraph::read(&doc, 1).unwrap()
    }
}

fn id(told: &Value) -> u32 {
    u32::try_from(told.as_u64().unwrap_or_else(|| panic!("no id: {told}"))).unwrap()
}

/// Writes the Shape Data row `row` of the shape `shape` as a file may hold it.
pub(super) fn write(doc: &mut Document, shape: u32, row: &str, value: &str) {
    write_cell(doc, shape, &CellAddr::in_row("Property", None, RowKey::name(row), "Value"), Cell::constant(Held::from_text(value)));
}

fn write_cell(doc: &mut Document, shape: u32, addr: &CellAddr, cell: Cell) {
    let place = doc.find_shape(Owner::Page(1), shape).unwrap().path;
    Arc::make_mut(&mut shape_mut(doc, 1, &place).unwrap().sheet).set_cell(addr, cell).unwrap();
}

/// Glues the end of the flow `flow` to `shape`, as a file may hold it.
pub(super) fn lead_to(doc: &mut Document, flow: u32, shape: u32) {
    let page = page_mut(doc, 1).unwrap();
    let is_its_end = |row: &Connect| row.from_sheet == flow && row.from_cell.as_deref() == Some("EndX");
    let moved = |row: &Connect| if is_its_end(row) { Connect { to_sheet: shape, ..row.clone() } } else { row.clone() };
    page.connects = Connects::from_vec(page.connects.iter().map(moved).collect());
}

/// Attaches the event `event` to the task `task` by its text handle.
pub(super) fn attach(doc: &mut Document, event: u32, task: u32) {
    for cell in ["X", "Y"] {
        let formula = format!("PAR(PNT(Sheet.{task}!Connections.X1,Sheet.{task}!Connections.Y1))");
        let addr = CellAddr::in_row("Control", None, RowKey::name("Row_1"), cell);
        write_cell(doc, event, &addr, Cell::with_formula(&formula, Some(Held::from_text("0"))));
    }
    let page = page_mut(doc, 1).unwrap();
    let glued = Connect {
        from_sheet: event,
        from_cell: Some(Arc::from("Controls.Row_1")),
        to_sheet: task,
        to_cell: Some(Arc::from("Connections.X1")),
        ..Connect::default()
    };
    page.connects = Connects::from_vec(page.connects.iter().cloned().chain([glued]).collect());
}

/// The end at the element whose shape is `shape`.
pub(super) fn at(graph: &ProcessGraph, shape: u32) -> Joined {
    Joined::Element(graph.elements.iter().position(|element| element.shape == shape).unwrap_or_else(|| panic!("{shape} is no element")))
}

/// The reason for which a flow of the kind `kind` between two elements is refused, as its fixed word; `allowed` for none.
pub(super) fn asked(graph: &ProcessGraph, kind: FlowKind, from: u32, to: u32) -> &'static str {
    asked_of(graph, kind, at(graph, from), at(graph, to))
}

pub(super) fn asked_of(graph: &ProcessGraph, kind: FlowKind, from: Joined, to: Joined) -> &'static str {
    may_join(graph, kind, from, to, None).map_or_else(|refusal| refusal.reason.word(), |()| "allowed")
}
