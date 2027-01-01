//! What the file of plain values asks of each page: a shape for every element, pool and lane, and an edge for every flow and association. A key names its page and its
//! shape. An envelope on a flow has no shape, and the two halves of data joined to a sequence flow have one edge between them.

use std::collections::{BTreeMap, HashMap, HashSet};

use diacraft_bpmn::model::Position;
use diacraft_bpmn::write::model::{Artifact, DataFlow, File, Gateway, Key, NodeKind, Process, Scope, Work};

/// What a shape of the file is, for what a shape of the diagram says of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Pool,
    Lane,
    /// A sub-process of any kind or a call activity, which the diagram says is expanded or not.
    Expandable,
    Task,
    Event(Position),
    Gateway(Gateway),
    Data,
    Message,
    Annotation,
    Group,
}

/// A shape of the diagram to make.
#[derive(Debug)]
pub(super) struct Wanted {
    pub key: Key,
    pub shape: u32,
    pub kind: Kind,
    /// The activity an attached event stands on.
    pub attached_to: Option<Key>,
    /// The flow nodes, data and artifacts that a sub-process holds, which are put after it on the plane.
    pub holds: Vec<Key>,
}

/// What an edge of the diagram joins and what it stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Joins {
    Sequence,
    Message,
    Association,
    /// A data association into the activity or event of this key.
    Input(Key),
    /// A data association out of the activity or event of this key.
    Output(Key),
    /// The one edge of data joined to a sequence flow, which names no element.
    Half,
    /// The leader of a text annotation.
    Leader,
}

/// An edge of the diagram to make.
#[derive(Debug)]
pub(super) struct Line {
    pub key: Key,
    /// The shape whose path it follows: a connector, or the annotation whose leader it is.
    pub shape: u32,
    pub joins: Joins,
    pub source: Key,
    pub target: Key,
    pub names_element: bool,
    /// The message whose envelope the flow shows.
    pub message: Option<Key>,
}

/// What one page asks.
#[derive(Debug, Default)]
pub(super) struct PageWanted {
    pub shapes: Vec<Wanted>,
    pub lines: Vec<Line>,
    /// The pools, each with the lanes it has.
    pub pools: Vec<(u32, Vec<u32>)>,
    /// The lines whose first half was met.
    halves: HashSet<Key>,
}

/// What `file` asks of each page, by the page's `ID`.
pub(super) fn wanted(file: &File) -> BTreeMap<u32, PageWanted> {
    let envelopes = envelopes(file);
    let mut pages: BTreeMap<u32, PageWanted> = BTreeMap::new();
    for page in &file.pages {
        let lanes = lanes_of(&page.processes);
        if let Some(collaboration) = &page.collaboration {
            for participant in &collaboration.participants {
                let Some((on, shape)) = place_of(participant.common.key) else { continue };
                let held = pages.entry(on).or_default();
                held.shapes.push(one(participant.common.key, shape, Kind::Pool));
                let own = participant.process.and_then(|process| lanes.get(&process)).cloned().unwrap_or_default();
                held.pools.push((shape, own));
            }
            for flow in &collaboration.flows {
                let line = Line { message: flow.message, ..line_of(flow.common.key, Joins::Message, flow.source, flow.target) };
                add_line(&mut pages, line);
            }
            for artifact in &collaboration.artifacts {
                add_artifact(&mut pages, artifact);
            }
        }
        for process in &page.processes {
            walk(&mut pages, &process.content);
        }
    }
    for message in &file.messages {
        if let Some((on, shape)) = place_of(message.key).filter(|_| !envelopes.contains(&message.key)) {
            pages.entry(on).or_default().shapes.push(one(message.key, shape, Kind::Message));
        }
    }
    pages
}

/// The messages that a flow shows as its envelope, which have no shape.
fn envelopes(file: &File) -> HashSet<Key> {
    let flows = file.pages.iter().filter_map(|page| page.collaboration.as_ref()).flat_map(|collaboration| &collaboration.flows);
    flows.filter_map(|flow| flow.message).collect()
}

/// The lanes of each process, by its key.
fn lanes_of(processes: &[Process]) -> HashMap<Key, Vec<u32>> {
    let lanes = |process: &Process| {
        let keys = process.content.lanes.iter().flat_map(|set| &set.lanes).filter_map(|lane| place_of(lane.common.key));
        keys.map(|(_, shape)| shape).collect()
    };
    processes.iter().map(|process| (process.common.key, lanes(process))).collect()
}

/// Asks for what the scope `first` and every sub-process in it hold, each shape on the page of its key.
fn walk(pages: &mut BTreeMap<u32, PageWanted>, first: &Scope) {
    let mut scopes = vec![first];
    while let Some(scope) = scopes.pop() {
        for lane in scope.lanes.iter().flat_map(|set| &set.lanes) {
            add(pages, lane.common.key, Kind::Lane);
        }
        for node in &scope.nodes {
            let key = node.common.key;
            let (kind, attached, holds) = match &node.kind {
                NodeKind::Activity { work: Work::SubProcess { content, .. }, .. } => {
                    scopes.push(content);
                    (Kind::Expandable, None, held_by(content))
                }
                NodeKind::Activity { work: Work::Call(_), .. } => (Kind::Expandable, None, Vec::new()),
                NodeKind::Activity { .. } => (Kind::Task, None, Vec::new()),
                NodeKind::Event { position, attached_to, .. } => (Kind::Event(*position), *attached_to, Vec::new()),
                NodeKind::Gateway(gateway) => (Kind::Gateway(*gateway), None, Vec::new()),
            };
            if let Some((on, shape)) = place_of(key) {
                pages.entry(on).or_default().shapes.push(Wanted { key, shape, kind, attached_to: attached, holds });
            }
            for flow in &node.inputs {
                add_data(pages, flow, Joins::Input(key), (flow.data, key));
            }
            for flow in &node.outputs {
                add_data(pages, flow, Joins::Output(key), (key, flow.data));
            }
        }
        for data in &scope.data {
            add(pages, data.common.key, Kind::Data);
        }
        for flow in &scope.flows {
            add_line(pages, line_of(flow.common.key, Joins::Sequence, flow.source, flow.target));
        }
        for artifact in &scope.artifacts {
            add_artifact(pages, artifact);
        }
    }
}

/// The keys of what `scope` holds itself.
fn held_by(scope: &Scope) -> Vec<Key> {
    let nodes = scope.nodes.iter().map(|node| node.common.key);
    let data = scope.data.iter().map(|data| data.common.key);
    let artifacts = scope.artifacts.iter().map(|artifact| match artifact {
        Artifact::Annotation { common, .. } | Artifact::Group { common, .. } | Artifact::Association { common, .. } => common.key,
    });
    nodes.chain(data).chain(artifacts).collect()
}

/// The data association `flow`: one edge for the two halves of one line, each with the key of the line.
fn add_data(pages: &mut BTreeMap<u32, PageWanted>, flow: &DataFlow, joins: Joins, (source, target): (Key, Key)) {
    let Some((on, _)) = place_of(flow.common.key) else { return };
    if flow.is_half {
        if pages.entry(on).or_default().halves.insert(flow.common.key) {
            add_line(pages, Line { names_element: false, ..line_of(flow.common.key, Joins::Half, flow.data, flow.data) });
        }
    } else {
        add_line(pages, line_of(flow.common.key, joins, source, target));
    }
}

fn add_artifact(pages: &mut BTreeMap<u32, PageWanted>, artifact: &Artifact) {
    match artifact {
        Artifact::Annotation { common, .. } => add(pages, common.key, Kind::Annotation),
        Artifact::Group { common, .. } => add(pages, common.key, Kind::Group),
        Artifact::Association { common, source, target, .. } => {
            let joins = if matches!(common.key, Key::Leader { .. }) { Joins::Leader } else { Joins::Association };
            add_line(pages, line_of(common.key, joins, *source, *target));
        }
    }
}

fn add(pages: &mut BTreeMap<u32, PageWanted>, key: Key, kind: Kind) {
    if let Some((on, shape)) = place_of(key) {
        pages.entry(on).or_default().shapes.push(one(key, shape, kind));
    }
}

fn add_line(pages: &mut BTreeMap<u32, PageWanted>, line: Line) {
    if let Some((on, _)) = place_of(line.key) {
        pages.entry(on).or_default().lines.push(line);
    }
}

fn one(key: Key, shape: u32, kind: Kind) -> Wanted {
    Wanted { key, shape, kind, attached_to: None, holds: Vec::new() }
}

fn line_of(key: Key, joins: Joins, source: Key, target: Key) -> Line {
    let shape = place_of(key).map_or(0, |(_, shape)| shape);
    Line { key, shape, joins, source, target, names_element: true, message: None }
}

/// The page and the shape that `key` names, when it names a shape.
pub(super) fn place_of(key: Key) -> Option<(u32, u32)> {
    match key {
        Key::Shape { page, shape } | Key::Leader { page, shape } | Key::PoolProcess { page, shape } => Some((page, shape)),
        _ => None,
    }
}
