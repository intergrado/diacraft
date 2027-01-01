//! The test vectors on where a file puts what it holds, each a test with its number, and what holds for any such file.

mod blocks;
mod hostile;
mod laws;
mod pages;
mod paths;
mod pools;
mod steps;

use diacraft_bpmn::Drawing;
use diacraft_bpmn::model::{Frame, Node, Place, Point};
use diacraft_bpmn::notes::{class, xpdl_class};

use crate::support::{assert_told, flow, noted, one_process, step, task};

/// In parts that a test may change: the places of its three steps and the paths of its two flows.
#[derive(Clone)]
pub(super) struct Second<'a> {
    s: Vec<&'a str>,
    t: Vec<&'a str>,
    e: Vec<&'a str>,
    f1: &'a str,
    f2: &'a str,
}

impl Second<'_> {
    pub(super) fn file(&self) -> String {
        let steps = [at(&start("s"), &self.s), at(&task("t"), &self.t), at(&end("e"), &self.e)].concat();
        one_process(&steps, &[along(&flow("f1", "s", "t"), self.f1), along(&flow("f2", "t", "e"), self.f2)].concat())
    }
}

impl Default for Second<'_> {
    fn default() -> Self {
        Second {
            s: vec!["100,100,36,36"],
            t: vec!["200,78,100,80"],
            e: vec!["360,200,36,36"],
            f1: "136,118 200,118",
            f2: "300,118 330,118 330,218 360,218",
        }
    }
}

/// A `NodeGraphicsInfo` for `x,y,w,h` or `x,y`, with the attributes that follow after a blank.
fn info(place: &str) -> String {
    let (numbers, attributes) = place.split_once(' ').unwrap_or((place, ""));
    let numbers: Vec<&str> = numbers.split(',').collect();
    let (x, y, size) = match numbers.as_slice() {
        [x, y] => (x, y, String::new()),
        [x, y, width, height] => (x, y, format!(r#"Width="{width}" Height="{height}""#)),
        _ => panic!("no place: {place}"),
    };
    format!(r#"<NodeGraphicsInfo {size} {attributes}><Coordinates XCoordinate="{x}" YCoordinate="{y}"/></NodeGraphicsInfo>"#)
}

/// `element` with `more` as its last child.
fn with(element: &str, more: &str) -> String {
    if let Some(head) = element.strip_suffix("/>") {
        let name = head.trim_start_matches('<').split(' ').next().unwrap();
        return format!("{head}>{more}</{name}>");
    }
    let (head, end) = element.rsplit_once("</").unwrap();
    format!("{head}{more}</{end}")
}

/// `element` with an entry for each of `places`. With none it has no graphics at all.
pub(super) fn at(element: &str, places: &[&str]) -> String {
    if places.is_empty() {
        return element.to_owned();
    }
    let places: String = places.iter().map(|place| info(place)).collect();
    with(element, &format!("<NodeGraphicsInfos>{places}</NodeGraphicsInfos>"))
}

/// The connector `element` with the path `points`, each `x,y` and a blank between two. With none it has no graphics at all. `attributes` are those of its one entry.
fn along_with(element: &str, points: &str, attributes: &str) -> String {
    if points.is_empty() {
        return element.to_owned();
    }
    let points: String = points
        .split(' ')
        .map(|point| {
            let (x, y) = point.split_once(',').unwrap();
            format!(r#"<Coordinates XCoordinate="{x}" YCoordinate="{y}"/>"#)
        })
        .collect();
    with(element, &format!("<ConnectorGraphicsInfos><ConnectorGraphicsInfo {attributes}>{points}</ConnectorGraphicsInfo></ConnectorGraphicsInfos>"))
}

pub(super) fn along(element: &str, points: &str) -> String {
    along_with(element, points, "")
}

pub(super) fn start(id: &str) -> String {
    step(id, "<Event><StartEvent/></Event>")
}

pub(super) fn end(id: &str) -> String {
    step(id, "<Event><EndEvent/></Event>")
}

/// An event on the border of the activity `on`.
pub(super) fn on_border(id: &str, on: &str) -> String {
    step(id, &format!(r#"<Event><IntermediateEvent Trigger="Timer" Target="{on}" Interrupting="false"/></Event>"#))
}

/// `file` with `parts` in the package before its processes.
pub(super) fn before_processes(file: &str, parts: &str) -> String {
    file.replacen("<WorkflowProcesses>", &format!("{parts}<WorkflowProcesses>"), 1)
}

fn near(one: f64, other: f64) -> bool {
    (one - other).abs() < 1e-6
}

fn is_at(point: Point, x: f64, y: f64) -> bool {
    near(point.0, x) && near(point.1, y)
}

/// The shape `id`, whatever page it is on.
fn shape<'d>(drawing: &'d Drawing, id: &str) -> &'d Node {
    let mut nodes = drawing.pages.iter().flat_map(|page| &page.nodes);
    nodes.find(|node| node.label.id.as_ref() == id).unwrap_or_else(|| panic!("no shape {id}"))
}

fn frame(place: &Place) -> Frame {
    match place {
        Place::At(frame) => *frame,
        other => panic!("not placed: {other:?}"),
    }
}

/// Holds when the middle of the shape `id` is at this point of its page.
fn assert_at(drawing: &Drawing, id: &str, x: f64, y: f64) {
    let found = frame(&shape(drawing, id).place).centre;
    assert!(is_at(found, x, y), "{id} is at {found:?}, not at {:?}", (x, y));
}

fn assert_size(drawing: &Drawing, id: &str, width: f64, height: f64) {
    let found = frame(&shape(drawing, id).place).size;
    assert!(is_at(found, width, height), "{id} is as large as {found:?}, not as {:?}", (width, height));
}

/// Holds when the first page is as large as this.
fn assert_page(drawing: &Drawing, width: f64, height: f64) {
    let found = drawing.pages[0].size.unwrap();
    assert!(is_at(found, width, height), "the page is {found:?}, not {:?}", (width, height));
}

/// Holds when a connector's path is `points`, as places on the page.
fn assert_path(path: &[Point], points: &[Point]) {
    let is_same = path.len() == points.len() && path.iter().zip(points).all(|(found, point)| is_at(*found, point.0, point.1));
    assert!(is_same, "the path is {path:?}, not {points:?}");
}

/// Holds when the file's places were used with the usual units, nothing was laid out, and `expected` and nothing else is told besides.
fn assert_placed(drawing: &Drawing, expected: &[(&str, u64, &[&str])]) {
    assert_placed_with(drawing, "96: not given", expected);
}

/// [`assert_placed`], with the units that `units` says.
fn assert_placed_with(drawing: &Drawing, units: &str, expected: &[(&str, u64, &[&str])]) {
    assert_eq!(noted(drawing, class::LAYOUT_MADE), (0, Vec::new()));
    let units = [units];
    let mut all: Vec<(&str, u64, &[&str])> = vec![(xpdl_class::UNITS_USED, 1, &units)];
    all.extend_from_slice(expected);
    assert_told(drawing, &all);
}
