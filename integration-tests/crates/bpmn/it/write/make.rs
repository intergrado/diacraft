//! The values of a file to write, each made in one place, so that a type with a new field changes one function here.

use std::sync::Arc;

use super::model::{
    Artifact, Bounds, Collaboration, Common, Data, DataFlow, DataKind, Diagram, Edge, File, Key, LaneSet, Look, Node, NodeKind, Page, Plane,
    Position, Process, Repeats, Resource, Row, Scope, Sequence, Shape, Task, Text, Trigger, Work,
};

pub fn text(value: &str) -> Text {
    Text::from(value)
}

/// The shape with the ID `shape` of the first page.
pub fn key(shape: u32) -> Key {
    Key::Shape { page: 1, shape }
}

pub fn common(key: Key, name: &str) -> Common {
    Common { key, name: text(name), documentation: text(""), categories: Vec::new(), rows: Vec::new(), settings: Arc::default() }
}

/// [`common`], with something of everything it can hold.
pub fn full(key: Key, name: &str) -> Common {
    let row = Row { name: text("Cost"), value: Some(text("12.5")), ..Row::default() };
    Common { documentation: text("Why"), categories: vec![text("Red")], rows: vec![row], ..common(key, name) }
}

pub fn file(pages: Vec<Page>) -> File {
    File {
        name: text(""),
        version: text("0.3.1"),
        namespace: None,
        kept: Vec::new(),
        resources: Vec::new(),
        messages: Vec::new(),
        pages,
        settings: Arc::default(),
        roots: Vec::new(),
    }
}

/// A page of 8.5 by 11 inches on which nothing is drawn yet.
pub fn page(page: u32, plane: Plane, collaboration: Option<Collaboration>, processes: Vec<Process>) -> Page {
    let diagram = Diagram {
        name: text(&format!("Page-{page}")),
        documentation: text(""),
        resolution: 96.0,
        page: Bounds { x: 0.0, y: 0.0, width: 816.0, height: 1056.0 },
        shapes: Vec::new(),
        edges: Vec::new(),
    };
    Page { page, plane, collaboration, processes, diagram, settings: Arc::default() }
}

pub fn resource(key: Key, name: &str, is_entity: bool) -> Resource {
    Resource { key, name: text(name), is_entity, settings: Arc::default() }
}

pub fn lane_set(name: &str, lanes: Vec<super::model::Lane>) -> LaneSet {
    LaneSet { name: text(name), lanes, settings: Arc::default() }
}

pub fn process(key: Key, name: &str, content: Scope) -> Process {
    Process { common: common(key, name), is_public: None, content, page_rows: Vec::new() }
}

/// A file of one page that holds one process of `content`, everything of it drawn.
pub fn one_process(content: Scope) -> File {
    drawn(file(vec![page(1, Plane::Process, None, vec![process(Key::PageProcess(1), "Page-1", content)])]))
}

/// [`one_process`] of flow nodes alone.
pub fn nodes(nodes: Vec<Node>) -> File {
    one_process(Scope { nodes, ..Scope::default() })
}

pub fn node(shape: u32, name: &str, kind: NodeKind) -> Node {
    Node { common: common(key(shape), name), kind, roles: Vec::new(), default: None, inputs: Vec::new(), outputs: Vec::new() }
}

pub fn activity(work: Work) -> NodeKind {
    NodeKind::Activity { work, repeats: Repeats::No, is_compensation: false }
}

pub fn task(shape: u32, name: &str) -> Node {
    node(shape, name, activity(Work::Task { task: Task::Plain, script: text("") }))
}

pub fn event(position: Position, triggers: &[Trigger]) -> NodeKind {
    NodeKind::Event { position, triggers: triggers.to_vec(), is_parallel: false, attached_to: None }
}

pub fn flow(shape: u32, source: u32, target: u32) -> Sequence {
    Sequence { common: common(key(shape), ""), source: key(source), target: key(target), condition: None }
}

pub fn data(shape: u32, name: &str, kind: DataKind) -> Data {
    Data { common: common(key(shape), name), kind }
}

/// A data object that shares the word `shared`, when it is not empty.
pub fn object(shape: u32, name: &str, shared: &str) -> Data {
    let shared = (!shared.is_empty()).then(|| text(shared));
    data(shape, name, DataKind::Object { is_collection: false, state: text(""), shared })
}

pub fn data_flow(shape: u32, data: u32, is_half: bool) -> DataFlow {
    DataFlow { common: common(key(shape), ""), data: key(data), is_half }
}

pub fn shape(of: Key, (x, y, width, height): (f64, f64, f64, f64)) -> Shape {
    let bounds = Bounds { x, y, width, height };
    Shape { of, bounds, is_horizontal: None, is_expanded: None, has_marker: None, label: None, look: Look::default() }
}

pub fn edge(key: Key, points: &[(f64, f64)]) -> Edge {
    Edge {
        key,
        names_element: true,
        points: points.to_vec(),
        from: None,
        to: None,
        is_initiating: None,
        name: text(""),
        label: None,
        look: Look::default(),
    }
}

/// `file`, with a box for everything that is a shape and a line for every flow, on the page of its key.
pub fn drawn(mut file: File) -> File {
    let (mut shapes, mut edges) = (Vec::new(), Vec::new());
    for page in &file.pages {
        if let Some(collaboration) = &page.collaboration {
            shapes.extend(collaboration.participants.iter().map(|participant| participant.common.key));
            edges.extend(collaboration.flows.iter().map(|flow| flow.common.key));
            draw_artifacts(&collaboration.artifacts, &mut shapes, &mut edges);
        }
        page.processes.iter().for_each(|process| draw_scope(&process.content, &mut shapes, &mut edges));
    }
    shapes.extend(file.messages.iter().map(|message| message.key));
    let page_of = |key: &Key| match key {
        Key::Shape { page, .. } | Key::Leader { page, .. } => *page,
        other => panic!("{other:?} is not drawn"),
    };
    for page in &mut file.pages {
        let mut left = 0.0;
        let mut next = || {
            left += 100.0;
            left
        };
        let shapes = shapes.iter().filter(|key| page_of(key) == page.page);
        page.diagram.shapes = shapes.map(|key| shape(*key, (next(), 100.0, 80.0, 60.0))).collect();
        let edges = edges.iter().filter(|key| page_of(key) == page.page);
        page.diagram.edges = edges.map(|key| edge(*key, &[(next(), 200.0), (next(), 200.0)])).collect();
    }
    file
}

fn draw_scope(scope: &Scope, shapes: &mut Vec<Key>, edges: &mut Vec<Key>) {
    shapes.extend(scope.lanes.iter().flat_map(|set| &set.lanes).map(|lane| lane.common.key));
    for node in &scope.nodes {
        shapes.push(node.common.key);
        edges.extend(node.inputs.iter().chain(&node.outputs).filter(|flow| !flow.is_half).map(|flow| flow.common.key));
        if let NodeKind::Activity { work: Work::SubProcess { content, .. }, .. } = &node.kind {
            draw_scope(content, shapes, edges);
        }
    }
    shapes.extend(scope.data.iter().map(|data| data.common.key));
    edges.extend(scope.flows.iter().map(|flow| flow.common.key));
    draw_artifacts(&scope.artifacts, shapes, edges);
}

fn draw_artifacts(artifacts: &[Artifact], shapes: &mut Vec<Key>, edges: &mut Vec<Key>) {
    for artifact in artifacts {
        match artifact {
            Artifact::Annotation { common, .. } | Artifact::Group { common, .. } => shapes.push(common.key),
            Artifact::Association { common, .. } => edges.push(common.key),
        }
    }
}
