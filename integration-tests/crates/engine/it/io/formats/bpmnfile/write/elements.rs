//! What a BPMN file has of the shapes and the flows of a drawing (sections D to I and L). The drawings are made with the commands a person has, and what no
//! command writes is written by hand. The file is compared as a tree: its elements and their attributes, never its text.

mod artifacts;
mod associations;
mod attached;
mod classes;
mod data;
mod drawn_flows;
mod flows;
mod hostile;
mod kept;
mod kinds;
mod left_out;
mod messages;
mod opened;
mod pages;
mod pools;
mod starters;

use std::sync::Arc;

use diacraft_container::xml::{self, El};
use diacraft_doc::{Cell, CellAddr, Connect, Connects, Document, Page, Shape, ShapeList};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::run;
use crate::support::native_common::Dir;

/// The elements that stand in the flow of a process.
const NODES: [&str; 22] = [
    "startEvent",
    "intermediateCatchEvent",
    "intermediateThrowEvent",
    "boundaryEvent",
    "endEvent",
    "task",
    "serviceTask",
    "sendTask",
    "receiveTask",
    "userTask",
    "manualTask",
    "businessRuleTask",
    "scriptTask",
    "callActivity",
    "subProcess",
    "transaction",
    "adHocSubProcess",
    "exclusiveGateway",
    "eventBasedGateway",
    "inclusiveGateway",
    "parallelGateway",
    "complexGateway",
];

/// What stands in a flow node and does not say its kind: the lists of its flows, and what a person wrote of it.
const ASIDE: [&str; 4] = ["incoming", "outgoing", "documentation", "extensionElements"];

/// A drawing that a test makes.
pub(in crate::io::formats::bpmnfile) struct Drawing {
    pub(in crate::io::formats::bpmnfile) s: Session,
    /// How many shapes were dropped beside the others.
    beside: u32,
}

/// A file that was written of a drawing.
pub(in crate::io::formats::bpmnfile) struct Out {
    root: El,
    pub(in crate::io::formats::bpmnfile) answer: Value,
    pub(in crate::io::formats::bpmnfile) dir: Dir,
}

/// Lanes, each with the names of what stands in it.
type Lanes = Vec<(String, Vec<String>)>;

impl Drawing {
    /// A new drawing of one page, whose `ID` is 1 and whose name is `Page-1`. Its pages keep their size, so that a place on one is the same after each drop (`page.md`).
    pub(in crate::io::formats::bpmnfile) fn new() -> Drawing {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"units": "us"}));
        run(&mut s, "page.auto_size", json!({"page": 1, "on": false}));
        Drawing { s, beside: 0 }
    }

    /// The drawing that `s` has open.
    pub(in crate::io::formats::bpmnfile) fn of(s: Session) -> Drawing {
        Drawing { s, beside: 0 }
    }

    /// Adds a page called `name`. → its `ID`.
    pub(in crate::io::formats::bpmnfile) fn page(&mut self, name: &str) -> u32 {
        let page = id_at(&run(&mut self.s, "page.add", json!({"name": name})), "id");
        run(&mut self.s, "page.auto_size", json!({"page": page, "on": false}));
        page
    }

    /// Drops the BPMN master `master` with the text `text` at `at`, in inches.
    pub(in crate::io::formats::bpmnfile) fn drop_at(&mut self, page: u32, master: &str, text: &str, at: [f64; 2]) -> u32 {
        let params = json!({"master": format!("bpmn.{master}"), "stencil": "bpmn", "page": page, "x": at[0], "y": at[1]});
        let id = id_at(&run(&mut self.s, "shape.drop", params), "id");
        self.write(page, id, text);
        id
    }

    /// Drops the BPMN master `master` with the text `text` to the right of the pools, on no other shape.
    pub(in crate::io::formats::bpmnfile) fn drop(&mut self, page: u32, master: &str, text: &str) -> u32 {
        let mut at = self.free_place();
        if master == "expanded-sub-process" {
            // It is six inches wide and takes in what is dropped on it, so it stands above the others.
            at = [20.0, 40.0 + 6.0 * f64::from(self.beside)];
        }
        self.drop_at(page, master, text, at)
    }

    /// Drops the BPMN master `master` with the text `text` and puts it in the container `container`.
    pub(in crate::io::formats::bpmnfile) fn put(&mut self, page: u32, container: u32, master: &str, text: &str) -> u32 {
        let id = self.drop(page, master, text);
        run(&mut self.s, "container.add_member", json!({"page": page, "ids": [id], "container": container}));
        id
    }

    /// Drops a plain rectangle with the text `text`.
    pub(in crate::io::formats::bpmnfile) fn rectangle(&mut self, page: u32, text: &str) -> u32 {
        let [x, y] = self.free_place();
        let id = id_at(&run(&mut self.s, "shape.drop", json!({"master": "rectangle", "page": page, "x": x, "y": y})), "id");
        self.write(page, id, text);
        id
    }

    /// Drops a pool with the text `text`, its middle `y` inches up. → its frame and its one lane.
    pub(in crate::io::formats::bpmnfile) fn pool(&mut self, page: u32, text: &str, y: f64) -> (u32, u32) {
        let frame = self.drop_at(page, "pool", text, [5.0, y]);
        (frame, self.lanes(page, frame)[0])
    }

    /// Draws a flow with the master `master` and the text `text`, each end as a command takes it: a shape, a connection point of one, or null for a loose end.
    pub(in crate::io::formats::bpmnfile) fn line(&mut self, page: u32, master: &str, text: &str, ends: [Value; 2]) -> u32 {
        self.beside += 1;
        // Far from every shape, so that nothing is glued and no container takes it.
        let flow = self.drop_at(page, master, "", [70.0, -f64::from(self.beside)]);
        for (end, target) in ["begin", "end"].into_iter().zip(ends).filter(|(_, target)| !target.is_null()) {
            run(&mut self.s, "connector.reconnect", json!({"page": page, "id": flow, "end": end, "target": target}));
        }
        self.write(page, flow, text);
        flow
    }

    /// Draws a flow with the master `master` and the text `text` from the shape `from` to the shape `to`.
    pub(in crate::io::formats::bpmnfile) fn flow(&mut self, page: u32, master: &str, text: &str, [from, to]: [u32; 2]) -> u32 {
        self.line(page, master, text, [json!({"id": from}), json!({"id": to})])
    }

    /// Draws a flow that no command joins because BPMN forbids it. A file may hold one, so its ends are glued by hand.
    pub(in crate::io::formats::bpmnfile) fn forbidden(&mut self, page: u32, master: &str, text: &str, [from, to]: [u32; 2]) -> u32 {
        let flow = self.line(page, master, text, [Value::Null, Value::Null]);
        self.by_hand(|doc| {
            for (end, shape) in [("BeginX", from), ("EndX", to)] {
                glue(doc, page, (flow, end), (shape, "PinX"));
            }
        });
        flow
    }

    /// Draws a plain line from the shape `from` to the shape `to`.
    pub(in crate::io::formats::bpmnfile) fn plain_line(&mut self, page: u32, from: u32, to: u32) -> u32 {
        id_at(&run(&mut self.s, "connector.add", json!({"page": page, "from": {"id": from}, "to": {"id": to}})), "id")
    }

    /// Glues the pin of the shape `id` to the own point of the flow `flow`, as an opened file has an envelope.
    pub(in crate::io::formats::bpmnfile) fn pin(&mut self, page: u32, id: u32, flow: u32) {
        let point = format!("LOCTOPAR(PNT(Sheet.{flow}!Connections.X1,Sheet.{flow}!Connections.Y1),Sheet.{flow}!EventXFMod,EventXFMod)");
        for (cell, pick) in [("PinX", "PNTX"), ("PinY", "PNTY")] {
            run(&mut self.s, "sheet.set_cell", json!({"page": page, "id": id, "cell": cell, "formula": format!("{pick}({point})+0DL")}));
        }
    }

    pub(in crate::io::formats::bpmnfile) fn lanes(&mut self, page: u32, frame: u32) -> Vec<u32> {
        let told = run(&mut self.s, "swimlane.info", json!({"page": page}));
        let structures = told["structures"].as_array().unwrap();
        let structure = structures.iter().find(|structure| structure["frame"] == frame).unwrap_or_else(|| panic!("no pool {frame} in {told}"));
        structure["lanes"].as_array().unwrap().iter().map(|lane| id_at(lane, "id")).collect()
    }

    pub(in crate::io::formats::bpmnfile) fn write(&mut self, page: u32, id: u32, text: &str) {
        if !text.is_empty() {
            run(&mut self.s, "shape.set_text", json!({"page": page, "id": id, "text": text}));
        }
    }

    /// Sets a row of the Shape Data of a shape as a person does.
    pub(in crate::io::formats::bpmnfile) fn set(&mut self, page: u32, id: u32, row: &str, value: impl Into<Value>) {
        run(&mut self.s, "shapedata.set", json!({"page": page, "id": id, "row": row, "value": value.into()}));
    }

    /// Writes a row of the Shape Data of a shape as a file may hold it: whatever text, or `TRUE` or `FALSE`.
    pub(in crate::io::formats::bpmnfile) fn say(&mut self, page: u32, id: u32, row: &str, word: &str) {
        let formula = if ["TRUE", "FALSE"].contains(&word) { word.to_owned() } else { format!("\"{word}\"") };
        run(&mut self.s, "sheet.set_cell", json!({"page": page, "id": id, "cell": format!("Prop.{row}"), "formula": formula, "force": true}));
    }

    /// Keeps `value` in the `User` row `row` of the sheet that `at` names.
    pub(in crate::io::formats::bpmnfile) fn keep(&mut self, at: &Value, row: &str, value: &str) {
        let with = |more: Value| {
            let mut params = at.clone();
            params.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
            params
        };
        // The section is there after its first row, so that a second time it is refused.
        let _ = self.s.execute("sheet.add_section", &with(json!({"section": "User"})));
        run(&mut self.s, "sheet.add_row", with(json!({"section": "User", "name": row})));
        run(&mut self.s, "sheet.set_cell", with(json!({"cell": format!("User.{row}.Value"), "formula": format!("\"{value}\"")})));
    }

    /// Links a shape to the page called `to`.
    pub(in crate::io::formats::bpmnfile) fn lead(&mut self, page: u32, id: u32, to: &str) {
        run(&mut self.s, "hyperlink.add", json!({"page": page, "ids": [id], "links": [{"sub_address": to}]}));
    }

    /// Puts the shapes `ids` on a layer that is not shown.
    pub(in crate::io::formats::bpmnfile) fn hide(&mut self, page: u32, ids: &[u32]) {
        run(&mut self.s, "layer.add", json!({"page": page, "name": "Hidden"}));
        run(&mut self.s, "layer.assign", json!({"page": page, "ids": ids, "layers": ["Hidden"]}));
        run(&mut self.s, "layer.set", json!({"page": page, "layer": "Hidden", "visible": false}));
    }

    /// Writes in the drawing what no command writes.
    pub(in crate::io::formats::bpmnfile) fn by_hand(&mut self, write: impl FnOnce(&mut Document)) {
        let done = self.s.edit("test: a record of a file", |doc| {
            write(doc);
            Ok(())
        });
        done.unwrap();
    }

    pub(in crate::io::formats::bpmnfile) fn doc(&self) -> &Document {
        self.s.document().unwrap()
    }

    /// The element whose name is `name` on the page `page`, as the command `bpmn.graph` tells it.
    fn told(&mut self, page: u32, name: &str) -> Value {
        let graph = run(&mut self.s, "bpmn.graph", json!({"page": page}));
        let mut elements = graph["elements"].as_array().unwrap().iter();
        elements.find(|element| element["name"] == name).unwrap_or_else(|| panic!("no {name} in {graph}")).clone()
    }

    /// The `ID` of the page called `name`.
    pub(in crate::io::formats::bpmnfile) fn page_called(&self, name: &str) -> u32 {
        self.doc().pages.iter().find(|page| &*page.name == name).unwrap_or_else(|| panic!("no page {name}")).id
    }

    /// Exports every page.
    pub(in crate::io::formats::bpmnfile) fn export(&mut self) -> Out {
        self.exported(json!({}))
    }

    /// Exports the pages `pages`.
    fn export_pages(&mut self, pages: &[u32]) -> Out {
        self.exported(json!({"pages": pages}))
    }

    /// Exports as `params` say. The drawing is after it what it was before.
    fn exported(&mut self, mut params: Value) -> Out {
        let (before, undo, is_dirty) = (self.doc().clone(), self.s.history().unwrap().undo_len(), self.s.is_dirty());
        let dir = Dir::new();
        params["path"] = json!(dir.path("a.bpmn"));
        let answer = run(&mut self.s, "file.export", params);
        assert!(*self.doc() == before, "an export changes nothing in the drawing");
        assert_eq!((self.s.history().unwrap().undo_len(), self.s.is_dirty()), (undo, is_dirty));
        Out { root: xml::parse(&dir.read("a.bpmn")).unwrap(), answer, dir }
    }

    /// The words in which an export is refused. It leaves no file.
    fn refusal(&mut self) -> String {
        let dir = Dir::new();
        let words = self.s.execute("file.export", &json!({"path": dir.path("a.bpmn")})).unwrap_err().to_string();
        assert!(dir.files().is_empty(), "{words}");
        words
    }

    fn free_place(&mut self) -> [f64; 2] {
        self.beside += 1;
        [20.0 + 3.0 * f64::from(self.beside % 12), 3.0 * f64::from(self.beside / 12)]
    }
}

impl Out {
    /// Every element of the model called `local`, in the order of the file. What the diagrams have is not among them.
    fn all(&self, local: &str) -> Vec<&El> {
        self.root.elements().filter(|el| !el.is("BPMNDiagram")).flat_map(everything).filter(|el| el.is(local)).collect()
    }

    /// The one element of the model whose id is `id`.
    fn with_id(&self, id: &str) -> &El {
        let mut found = self.root.elements().filter(|el| !el.is("BPMNDiagram")).flat_map(everything).filter(|el| el.attr("id") == Some(id));
        let one = found.next().unwrap_or_else(|| panic!("no {id} in {:?}", self.root));
        assert!(found.next().is_none(), "{id} is there twice");
        one
    }

    /// The flow node called `name`.
    fn node(&self, name: &str) -> &El {
        let nodes = self.root.elements().filter(|el| !el.is("BPMNDiagram")).flat_map(everything);
        let mut found = nodes.filter(|el| NODES.contains(&el.local()) && el.attr("name") == Some(name));
        found.next().unwrap_or_else(|| panic!("no node {name} in {:?}", self.root))
    }

    /// The element of the model that holds the one whose id is `id`.
    fn holder(&self, id: &str) -> &El {
        let mut all = everything(&self.root).into_iter();
        all.find(|el| el.elements().any(|held| held.attr("id") == Some(id))).unwrap_or_else(|| panic!("no {id} in {:?}", self.root))
    }

    /// The edge of the diagram that is drawn for the flow whose id is `id`.
    fn edge(&self, id: &str) -> &El {
        let edges = self.root.children_named("BPMNDiagram").flat_map(everything);
        let mut found = edges.filter(|el| el.is("BPMNEdge") && el.attr("id") == Some(format!("{id}_di").as_str()));
        found.next().unwrap_or_else(|| panic!("no edge of {id} in {:?}", self.root))
    }

    /// The ids of what the diagrams show as shapes, in the order of the file.
    fn shown(&self) -> Vec<&str> {
        let shapes = self.root.children_named("BPMNDiagram").flat_map(everything).filter(|el| el.is("BPMNShape"));
        shapes.filter_map(|shape| shape.attr("bpmnElement")).collect()
    }

    /// The processes, each with its flow nodes: see [`outline`].
    fn processes(&self) -> Vec<String> {
        self.all("process").into_iter().map(outline).collect()
    }

    /// The lanes of the element `el` by their sets: the name of the set, and each lane with the names of what stands in it.
    fn lane_sets(&self, el: &El) -> Vec<(String, Lanes)> {
        let lane = |lane: &El| (name(lane), lane.children_named("flowNodeRef").map(|node| name(self.with_id(node.text().trim()))).collect());
        el.children_named("laneSet").map(|set| (name(set), set.children_named("lane").map(lane).collect())).collect()
    }

    /// Each diagram: its name, and the id of what its plane shows.
    fn planes(&self) -> Vec<(String, String)> {
        let shown = |diagram: &El| diagram.child("BPMNPlane").and_then(|plane| plane.attr("bpmnElement")).unwrap().to_owned();
        self.root.children_named("BPMNDiagram").map(|diagram| (name(diagram), shown(diagram))).collect()
    }

    /// The shape of the diagram that shows the flow node called `name`.
    fn drawn(&self, name: &str) -> &El {
        let id = self.node(name).attr("id");
        let mut shapes = self.root.children_named("BPMNDiagram").flat_map(everything).filter(|el| el.is("BPMNShape"));
        shapes.find(|shape| shape.attr("bpmnElement") == id).unwrap_or_else(|| panic!("no shape of {name}"))
    }

    pub(in crate::io::formats::bpmnfile) fn classes(&self) -> Vec<&str> {
        self.answer["written"]["notes"].as_array().unwrap().iter().map(|note| note["class"].as_str().unwrap()).collect()
    }

    /// The count of the class `class` and its first cases.
    fn noted(&self, class: &str) -> (u64, Vec<String>) {
        let mut notes = self.answer["written"]["notes"].as_array().unwrap().iter();
        notes.find(|note| note["class"] == class).map_or((0, Vec::new()), |note| {
            let cases = note["cases"].as_array().unwrap().iter().map(|case| case.as_str().unwrap().to_owned()).collect();
            (note["count"].as_u64().unwrap(), cases)
        })
    }

    fn assert_noted(&self, class: &str, count: u64, cases: &[&str]) {
        assert_eq!(self.noted(class), (count, cases.iter().map(|case| (*case).to_owned()).collect()), "{class}: {}", self.answer["written"]);
    }

    /// The file opened again.
    pub(in crate::io::formats::bpmnfile) fn opened(&self) -> Drawing {
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": self.dir.path("a.bpmn")}));
        Drawing { s, beside: 0 }
    }
}

pub(in crate::io::formats::bpmnfile) fn id_at(told: &Value, key: &str) -> u32 {
    u32::try_from(told[key].as_u64().unwrap_or_else(|| panic!("no {key} in {told}"))).unwrap()
}

/// `el` and everything in it, each before what it holds.
fn everything(el: &El) -> Vec<&El> {
    let mut found = Vec::new();
    let mut left = vec![el];
    while let Some(el) = left.pop() {
        found.push(el);
        let held: Vec<&El> = el.elements().collect();
        left.extend(held.into_iter().rev());
    }
    found
}

/// The ids of what the flow or the association `el` runs from and to. A data association says them in elements of their own.
fn ends(el: &El) -> [String; 2] {
    let said = |end: &str| el.child(end).map(|end| end.text().trim().to_owned()).unwrap_or_default();
    ["sourceRef", "targetRef"].map(|end| el.attr(end).map_or_else(|| said(end), str::to_owned))
}

fn name(el: &El) -> String {
    el.attr("name").unwrap_or_default().to_owned()
}

/// The element `el` with its name, and in brackets the flow nodes in it, each told in the same way.
fn outline(el: &El) -> String {
    let named = el.attr("name").map(|name| format!(" {name}")).unwrap_or_default();
    let held: Vec<String> = el.elements().filter(|held| NODES.contains(&held.local())).map(outline).collect();
    let held = if held.is_empty() { String::new() } else { format!(" [{}]", held.join(", ")) };
    format!("{}{named}{held}", el.local())
}

/// What kind of thing `el` is: its element, its attributes but for its id and its name, and in brackets what else it holds, each told in the same way.
fn kind(el: &El) -> String {
    let attributes = el.attrs.iter().filter(|(name, _)| !["id", "name"].contains(&name.as_str()));
    let attributes: String = attributes.map(|(name, value)| format!(" {name}={value}")).collect();
    let held: Vec<String> = el.elements().filter(|held| !ASIDE.contains(&held.local())).map(kind).collect();
    let held = if held.is_empty() { String::new() } else { format!(" [{}]", held.join(", ")) };
    format!("{}{attributes}{held}", el.local())
}

/// The page `id`, to change.
fn page_of(doc: &mut Document, id: u32) -> &mut Page {
    let at = doc.pages.iter().position(|page| page.id == id).unwrap();
    Arc::make_mut(doc.pages.get_mut(at).unwrap())
}

/// The shape `id` on the page `page` itself, to change.
fn shape_of(doc: &mut Document, page: u32, id: u32) -> &mut Shape {
    let page = page_of(doc, page);
    let at = page.shapes.iter().position(|shape| shape.id == id).unwrap();
    Arc::make_mut(page.shapes.get_mut(at).unwrap())
}

/// Writes a cell of a shape as a file may hold it: a formula and the value it had.
fn write_cell(doc: &mut Document, [page, id]: [u32; 2], addr: &CellAddr, formula: &str) {
    let cell = Cell::with_formula(formula, Some(diacraft_doc::Value::from_text("0")));
    Arc::make_mut(&mut shape_of(doc, page, id).sheet).set_cell(addr, cell).unwrap();
}

/// Adds a `Connect` row to the page `page`: the cell of a shape, and the cell of another that it is glued to.
fn glue(doc: &mut Document, page: u32, (from, from_cell): (u32, &str), (to, to_cell): (u32, &str)) {
    let page = page_of(doc, page);
    let mut rows: Vec<Connect> = page.connects.iter().cloned().collect();
    let (from_cell, to_cell) = (Some(Arc::from(from_cell)), Some(Arc::from(to_cell)));
    rows.push(Connect { from_sheet: from, from_cell, to_sheet: to, to_cell, ..Connect::default() });
    page.connects = Connects::from_vec(rows);
}

/// Writes the ties of a shape by hand: each code with the shapes it names.
pub(in crate::io::formats::bpmnfile) fn tie(doc: &mut Document, at: [u32; 2], ties: &[(u8, &[u32])]) {
    let named = |ids: &[u32]| ids.iter().map(|id| format!(",Sheet.{id}!SheetRef()")).collect::<String>();
    let calls: Vec<String> = ties.iter().map(|(code, ids)| format!("DEPENDSON({code}{})", named(ids))).collect();
    write_cell(doc, at, &CellAddr::direct("Relationships"), &format!("SUM({})", calls.join(",")));
}
