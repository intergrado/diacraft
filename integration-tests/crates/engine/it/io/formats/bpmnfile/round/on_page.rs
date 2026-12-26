//! One page of a drawing while it is read: its elements, flows, pools and lanes as the public queries tell them, and the id of each.

use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};

use super::cells;
use super::exception::ROUND_ITS_LANES;
use crate::io::formats::bpmnfile::write::elements::{Drawing, id_at};
use crate::run;

/// The units of a diagram in an inch of a page that keeps no other number.
const RESOLUTION: f64 = 96.0;

/// How near two corners of a line are to be one, and how much longer the way by a point may be for the point to be on the straight way, in units of the diagram.
const NEAR: f64 = 0.002;
const STRAIGHT: f64 = 1.0e-6;

/// The headings that a new lane has.
const NEW_HEADINGS: [&str; 2] = ["Function", "Lane"];

/// The kinds of `bpmn.graph` that a file calls by another word in the ids it makes.
const CALLED: [(&str, &str); 13] = [
    ("start_event", "event"),
    ("intermediate_event", "event"),
    ("end_event", "event"),
    ("task", "activity"),
    ("sub_process", "activity"),
    ("call_activity", "activity"),
    ("data_object", "data"),
    ("data_store", "data"),
    ("text_annotation", "artifact"),
    ("group", "artifact"),
    ("message", "message"),
    ("lane", "lane"),
    ("pool", "pool"),
];

pub(super) struct OnPage {
    pub(super) id: u32,
    /// The answer of `bpmn.graph`.
    pub(super) graph: Value,
    /// The lanes that no pool has.
    pub(super) loose: Vec<u32>,
    /// The structures of `swimlane.info`.
    structures: Vec<Value>,
    is_opened: bool,
    units: f64,
    height: f64,
    /// The id of each shape of the process, and whether the drawing keeps it.
    ids: HashMap<u32, (String, bool)>,
    /// What `shape.placement` tells of each shape that is no flow.
    placed: HashMap<u32, Value>,
}

impl OnPage {
    /// Reads the page `id` of `d`. `kept` holds every id that the drawing keeps.
    pub(super) fn of(d: &mut Drawing, id: u32, kept: &HashSet<String>, is_opened: bool) -> OnPage {
        let graph = run(&mut d.s, "bpmn.graph", json!({"page": id}));
        let structures = list(&run(&mut d.s, "swimlane.info", json!({"page": id}))["structures"]).to_vec();
        let sheet = &cells::page(d.doc(), id).sheet;
        // In inches, whatever unit the page shows its size in.
        let height = sheet.cell("PageHeight").and_then(|cell| cell.value.as_ref()?.number()).unwrap();
        let units = cells::user(sheet, "bpmn_resolution").map_or(RESOLUTION, |said| said.parse().unwrap());
        let mut on = OnPage { id, graph, loose: Vec::new(), structures, is_opened, units, height, ids: HashMap::new(), placed: HashMap::new() };
        on.loose = on.loose_lanes();
        let shapes = on.shapes();
        for (shape, word) in &shapes {
            let own = cells::data(&cells::shape(d.doc(), id, *shape).sheet, "BpmnId");
            let is_kept = own.is_some();
            on.ids.insert(*shape, (own.unwrap_or_else(|| made(kept, format!("{word}_{id}_{shape}"))), is_kept));
        }
        let still: Vec<u32> = shapes.iter().filter(|(_, word)| *word != "flow").map(|(shape, _)| *shape).collect();
        if !still.is_empty() {
            let told = run(&mut d.s, "shape.placement", json!({"page": id, "ids": still}));
            on.placed = list(&told["shapes"]).iter().map(|shape| (id_at(shape, "id"), shape.clone())).collect();
        }
        on
    }

    /// The id that a file has for the shape `shape`.
    pub(super) fn id_of(&self, shape: u32) -> &str {
        self.ids.get(&shape).map_or("something that is not in the process", |(id, _)| id.as_str())
    }

    /// The id of the pool `frame` as what stands in it says it.
    pub(super) fn pool(&self, frame: u32) -> &str {
        if self.is_made_round(frame) { ROUND_ITS_LANES } else { self.id_of(frame) }
    }

    /// Whether the file had lanes and no pool where the opened drawing has the pool `frame`: a pool of the file has an id.
    pub(super) fn is_made_round(&self, frame: u32) -> bool {
        self.is_opened && self.ids.get(&frame).is_none_or(|(_, is_kept)| !is_kept)
    }

    /// The lanes of the pool `frame` that are something to a reader: not one alone without a heading.
    pub(super) fn lanes(&self, frame: u32) -> Vec<u32> {
        let mut pools = list(&self.graph["pools"]).iter();
        let lanes: Vec<u32> = pools.find(|pool| pool["shape"] == frame).map(|pool| numbers(&pool["lanes"])).unwrap_or_default();
        if let [one] = lanes.as_slice() {
            let heading = self.heading(*one);
            // The pool and its lanes are elements of the graph too.
            let is_part = |element: &Value| ["pool", "lane"].map(Value::from).contains(&element["kind"]);
            let is_empty = list(&self.graph["elements"]).iter().all(|element| element["pool"] != frame || is_part(element));
            if heading.is_empty() || (is_empty && NEW_HEADINGS.contains(&heading)) {
                return Vec::new();
            }
        }
        lanes
    }

    /// The heading of the lane `lane` of a pool.
    pub(super) fn heading(&self, lane: u32) -> &str {
        let mut lanes = self.structures.iter().flat_map(|structure| list(&structure["lanes"]));
        lanes.find(|told| told["id"] == lane).and_then(|told| told["text"].as_str()).unwrap_or_default().trim()
    }

    /// Which way the lanes of the pool `frame` lie.
    pub(super) fn orientation(&self, frame: u32) -> &str {
        let structure = self.structures.iter().find(|structure| structure["frame"] == frame);
        structure.and_then(|structure| structure["orientation"].as_str()).unwrap_or_default()
    }

    /// The left and the upper edge of the shape `shape`, from the upper left corner of the page, and its size, in units of the diagram.
    pub(super) fn place(&self, shape: u32) -> Vec<f64> {
        let told = &self.placed[&shape];
        let [x, y, width, height] = ["x", "y", "width", "height"].map(|key| number(&told[key]));
        let (left, bottom) = (x - number(&told["pin"]["x"]), y - number(&told["pin"]["y"]));
        [left, self.height - bottom - height, width, height].map(|inches| inches * self.units).to_vec()
    }

    /// How far the shape `shape` is turned, 0 for one that stands upright.
    pub(super) fn angle(&self, shape: u32) -> f64 {
        number(&self.placed[&shape]["angle"])
    }

    /// `points`, in inches, without those that are on the way between two others, in units of the diagram from the upper left corner of the page.
    pub(super) fn path(&self, points: &[Value]) -> Vec<f64> {
        let points = points.iter().map(|point| [number(&point[0]), self.height - number(&point[1])].map(|inches| inches * self.units));
        let mut bends: Vec<[f64; 2]> = Vec::new();
        for point in points {
            if bends.last().is_some_and(|last| distance(*last, point) < NEAR) {
                continue;
            }
            while let [.., from, by] = bends.as_slice()
                && is_between(*from, *by, point)
            {
                bends.pop();
            }
            bends.push(point);
        }
        bends.concat()
    }

    /// Every shape of the process with the word that the ids made for its kind begin with.
    fn shapes(&self) -> Vec<(u32, &'static str)> {
        let word = |element: &Value| {
            let kind = element["kind"].as_str().unwrap();
            CALLED
                .iter()
                .find(|(called, _)| *called == kind)
                .map_or(if kind.ends_with("_gateway") { "gateway" } else { "activity" }, |(_, word)| *word)
        };
        let mut shapes: Vec<(u32, &'static str)> =
            list(&self.graph["elements"]).iter().map(|element| (id_at(element, "shape"), word(element))).collect();
        for pool in list(&self.graph["pools"]) {
            shapes.push((id_at(pool, "shape"), "pool"));
            shapes.extend(numbers(&pool["lanes"]).into_iter().map(|lane| (lane, "lane")));
        }
        shapes.extend(self.loose.iter().map(|lane| (*lane, "lane")));
        shapes.extend(list(&self.graph["flows"]).iter().map(|flow| (id_at(flow, "shape"), "flow")));
        shapes
    }

    fn loose_lanes(&self) -> Vec<u32> {
        let of_pools: HashSet<u32> = list(&self.graph["pools"]).iter().flat_map(|pool| numbers(&pool["lanes"])).collect();
        let in_lists = self.structures.iter().flat_map(|structure| list(&structure["lanes"])).map(|lane| id_at(lane, "id"));
        let holding = list(&self.graph["elements"]).iter().filter_map(|element| element["lane"].as_u64()?.try_into().ok());
        let mut met = of_pools;
        in_lists.chain(holding).filter(|lane| met.insert(*lane)).collect()
    }
}

/// The first of `base`, `base_1`, `base_2`, that no element of the drawing keeps.
pub(super) fn made(kept: &HashSet<String>, base: String) -> String {
    let next = (1..).map(|n| format!("{base}_{n}"));
    std::iter::once(base.clone()).chain(next).find(|id| !kept.contains(id)).unwrap()
}

/// The items of `told`, none for what is no list.
pub(super) fn list(told: &Value) -> &[Value] {
    told.as_array().map_or(&[], Vec::as_slice)
}

fn numbers(told: &Value) -> Vec<u32> {
    list(told).iter().map(|number| number.as_u64().unwrap().try_into().unwrap()).collect()
}

/// A number that an answer gives as one or as its text.
fn number(told: &Value) -> f64 {
    told.as_f64().or_else(|| told.as_str()?.parse().ok()).unwrap_or_else(|| panic!("{told} is no number"))
}

fn distance([ax, ay]: [f64; 2], [bx, by]: [f64; 2]) -> f64 {
    (ax - bx).hypot(ay - by)
}

/// Whether `by` is on the straight way between `from` and `to`.
fn is_between(from: [f64; 2], by: [f64; 2], to: [f64; 2]) -> bool {
    distance(from, by) + distance(by, to) - distance(from, to) < STRAIGHT
}
