//! The limits of a file to write: one table of the name, the number and the words of each, and the count of what a file holds against it before anything is made of it.

use std::collections::HashSet;

use super::Refusal;
use super::model::{Artifact, Bounds, Collaboration, Common, DataFlow, Diagram, File, Key, Node, NodeKind, Process, Scope, Work};
use super::number::number;
use crate::limits::{
    MAX_ATTRIBUTE_BYTES, MAX_FILE_BYTES, MAX_LANES, MAX_LINKS, MAX_NODES, MAX_PAGES, MAX_POOLS, MAX_ROWS_EACH, MAX_SUB_PROCESS_DEPTH, MAX_UNITS,
    MAX_WAYPOINTS, MAX_WAYPOINTS_EACH,
};

const PAGES: Limit =
    Limit { what: What::Pages, most: MAX_PAGES, words: "this drawing has more than # pages, the most that DiaCraft writes into one process model" };
const SHAPES: Limit = Limit {
    what: What::Shapes,
    most: MAX_NODES,
    words: "this drawing has more than # BPMN shapes, the most that DiaCraft writes into one process model",
};
const FLOWS: Limit =
    Limit { what: What::Flows, most: MAX_LINKS, words: "this drawing has more than # flows, the most that DiaCraft writes into one process model" };
const POOLS: Limit =
    Limit { what: What::Pools, most: MAX_POOLS, words: "this drawing has more than # pools, the most that DiaCraft writes into one process model" };
const LANES: Limit = Limit {
    what: What::Lanes,
    most: MAX_LANES,
    words: "this drawing has more than # lanes in one pool, the most that DiaCraft writes into one process model",
};
const DEPTH: Limit = Limit {
    what: What::Depth,
    most: MAX_SUB_PROCESS_DEPTH,
    words: "this drawing has more than # sub-processes one inside the next, the most that DiaCraft writes into one process model",
};
const POINTS_EACH: Limit = Limit {
    what: What::PointsOfOne,
    most: MAX_WAYPOINTS_EACH,
    words: "a connector of this drawing has more than # points, the most that DiaCraft writes into a process model for one",
};
const POINTS: Limit = Limit {
    what: What::Points,
    most: MAX_WAYPOINTS,
    words: "this drawing has more than # points in its connectors, the most that DiaCraft writes into one process model",
};
const COORDINATE: Limit = Limit {
    what: What::Coordinate,
    most: MAX_UNITS as usize,
    words: "this drawing has a place or a size more than # units from zero, the most that DiaCraft writes into a process model",
};
const ROWS: Limit = Limit {
    what: What::Rows,
    most: MAX_ROWS_EACH,
    words: "an element of this drawing has more than # rows of Shape Data, the most that DiaCraft writes into a process model for one",
};
/// Held by the text as it grows, so it is in no count before.
pub(super) const ATTRIBUTE: Limit = Limit {
    what: What::Attribute,
    most: MAX_ATTRIBUTE_BYTES,
    words: "a text of this drawing takes more than # KiB in a process model, the most that DiaCraft writes into one",
};
/// Held by the text as it grows, so it is in no count before.
pub(super) const FILE: Limit = Limit {
    what: What::File,
    most: MAX_FILE_BYTES,
    words: "the process model of this drawing takes more than # MiB, the most that DiaCraft writes into one file",
};

/// Every limit of a file to write.
pub(super) const TABLE: [Limit; 12] = [PAGES, SHAPES, FLOWS, POOLS, LANES, DEPTH, POINTS_EACH, POINTS, COORDINATE, ROWS, ATTRIBUTE, FILE];

/// A limit: what is counted, the most of it, and the sentence that names it, with `#` where the number stands.
#[derive(Clone, Copy, Debug)]
pub(super) struct Limit {
    pub(super) what: What,
    pub(super) most: usize,
    words: &'static str,
}

/// What a limit counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum What {
    Pages,
    Shapes,
    Flows,
    Pools,
    Lanes,
    Depth,
    PointsOfOne,
    Points,
    Coordinate,
    Rows,
    Attribute,
    File,
}

/// What a file holds of the things that have a limit over all of it.
#[derive(Default)]
struct Counts {
    shapes: usize,
    flows: usize,
    pools: usize,
    /// The keys of the pools and lanes, whose shapes are no BPMN shapes of the count.
    frames: HashSet<Key>,
}

impl Limit {
    /// The refusal of a file past this limit, in its words.
    pub(super) fn refusal(&self) -> Refusal {
        let shown = match self.what {
            What::Attribute => self.most >> 10,
            What::File => self.most >> 20,
            _ => self.most,
        };
        Refusal::Limit(self.words.replacen('#', &grouped(shown), 1))
    }
}

/// Refuses a file that passes a limit of `table`, with the name of the first one it is found to pass. It makes nothing of the file and calls nothing for a sub-process in another.
pub(super) fn check(file: &File, table: &[Limit]) -> Result<(), Refusal> {
    within(table, What::Pages, file.pages.len())?;
    let mut counts = model_counts(file, table)?;
    let (shapes, edges) = diagram_counts(file, table, &counts.frames)?;
    counts.shapes = counts.shapes.max(shapes);
    counts.flows = counts.flows.max(edges);
    within(table, What::Shapes, counts.shapes)?;
    within(table, What::Flows, counts.flows)?;
    within(table, What::Pools, counts.pools)
}

fn within(table: &[Limit], what: What, count: usize) -> Result<(), Refusal> {
    match table.iter().find(|limit| limit.what == what) {
        Some(limit) if count > limit.most => Err(limit.refusal()),
        _ => Ok(()),
    }
}

/// What the collaborations, the processes and the messages of `file` hold.
fn model_counts(file: &File, table: &[Limit]) -> Result<Counts, Refusal> {
    let mut counts = Counts::default();
    for message in &file.messages {
        rows(table, message)?;
    }
    let collaborations = || file.pages.iter().filter_map(|page| page.collaboration.as_ref());
    let shown: HashSet<Key> =
        collaborations().flat_map(|collaboration| &collaboration.participants).filter_map(|participant| participant.process).collect();
    for collaboration in collaborations() {
        collaboration_counts(collaboration, table, &mut counts)?;
    }
    for process in file.pages.iter().flat_map(|page| &page.processes) {
        process_counts(process, &shown, table, &mut counts)?;
    }
    Ok(counts)
}

fn collaboration_counts(collaboration: &Collaboration, table: &[Limit], counts: &mut Counts) -> Result<(), Refusal> {
    rows(table, &collaboration.common)?;
    within(table, What::Rows, collaboration.page_rows.len())?;
    for participant in &collaboration.participants {
        rows(table, &participant.common)?;
        counts.frames.insert(participant.common.key);
    }
    counts.pools = counts.pools.saturating_add(collaboration.participants.len());
    for flow in &collaboration.flows {
        rows(table, &flow.common)?;
    }
    counts.flows = counts.flows.saturating_add(collaboration.flows.len());
    artifact_counts(&collaboration.artifacts, table, counts)
}

/// What `process` and every sub-process in it hold, with a list of what is still to come and no call into itself.
fn process_counts(process: &Process, shown: &HashSet<Key>, table: &[Limit], counts: &mut Counts) -> Result<(), Refusal> {
    rows(table, &process.common)?;
    within(table, What::Rows, process.page_rows.len())?;
    // Lanes of a process that no participant shows come back in a pool of their own.
    let has_lanes = process.content.lanes.iter().any(|set| !set.lanes.is_empty());
    if has_lanes && !shown.contains(&process.common.key) {
        counts.pools = counts.pools.saturating_add(1);
    }
    let mut open = vec![(&process.content, 0_usize)];
    while let Some((scope, depth)) = open.pop() {
        within(table, What::Depth, depth)?;
        scope_counts(scope, table, counts)?;
        for node in &scope.nodes {
            if let NodeKind::Activity { work: Work::SubProcess { content, page_rows, .. }, .. } = &node.kind {
                within(table, What::Rows, page_rows.len())?;
                open.push((content, depth.saturating_add(1)));
            }
        }
    }
    Ok(())
}

/// What one process or sub-process holds of its own.
fn scope_counts(scope: &Scope, table: &[Limit], counts: &mut Counts) -> Result<(), Refusal> {
    let lanes = scope.lanes.iter().map(|set| set.lanes.len()).fold(0_usize, usize::saturating_add);
    within(table, What::Lanes, lanes)?;
    for lane in scope.lanes.iter().flat_map(|set| &set.lanes) {
        rows(table, &lane.common)?;
        counts.frames.insert(lane.common.key);
    }
    counts.shapes = counts.shapes.saturating_add(scope.nodes.len()).saturating_add(scope.data.len());
    counts.flows = counts.flows.saturating_add(scope.flows.len());
    for node in &scope.nodes {
        node_counts(node, table, counts)?;
    }
    for data in &scope.data {
        rows(table, &data.common)?;
    }
    for flow in &scope.flows {
        rows(table, &flow.common)?;
    }
    artifact_counts(&scope.artifacts, table, counts)
}

/// The rows of `node` and of its data associations, which count as flows: the two that stand for data joined to a flow are one.
fn node_counts(node: &Node, table: &[Limit], counts: &mut Counts) -> Result<(), Refusal> {
    rows(table, &node.common)?;
    for flow in node.inputs.iter().chain(&node.outputs) {
        rows(table, &flow.common)?;
    }
    let is_whole = |flow: &&DataFlow| !flow.is_half;
    counts.flows = counts.flows.saturating_add(node.inputs.len()).saturating_add(node.outputs.iter().filter(is_whole).count());
    Ok(())
}

fn artifact_counts(artifacts: &[Artifact], table: &[Limit], counts: &mut Counts) -> Result<(), Refusal> {
    for artifact in artifacts {
        match artifact {
            Artifact::Annotation { common, .. } | Artifact::Group { common, .. } => {
                counts.shapes = counts.shapes.saturating_add(1);
                rows(table, common)?;
            }
            Artifact::Association { common, .. } => {
                counts.flows = counts.flows.saturating_add(1);
                rows(table, common)?;
            }
        }
    }
    Ok(())
}

fn rows(table: &[Limit], common: &Common) -> Result<(), Refusal> {
    within(table, What::Rows, common.rows.len())
}

/// How many shapes that are no pool or lane, and how many edges, the diagrams of `file` draw. Their points and numbers are within the limits.
fn diagram_counts(file: &File, table: &[Limit], frames: &HashSet<Key>) -> Result<(usize, usize), Refusal> {
    let (mut shapes, mut edges, mut points) = (0_usize, 0_usize, 0_usize);
    for page in &file.pages {
        let diagram = &page.diagram;
        shapes = shapes.saturating_add(diagram.shapes.iter().filter(|shape| !frames.contains(&shape.of)).count());
        edges = edges.saturating_add(diagram.edges.len());
        for edge in &diagram.edges {
            within(table, What::PointsOfOne, edge.points.len())?;
            points = points.saturating_add(edge.points.len());
        }
        within(table, What::Points, points)?;
        places(diagram, table)?;
    }
    Ok((shapes, edges))
}

/// Refuses a diagram with a number past the furthest coordinate. What is no number at all is left to the writing of it.
fn places(diagram: &Diagram, table: &[Limit]) -> Result<(), Refusal> {
    let Some(limit) = table.iter().find(|limit| limit.what == What::Coordinate) else { return Ok(()) };
    let most = u32::try_from(limit.most).map_or(f64::INFINITY, f64::from);
    let is_past = |value: &f64| value.abs() > most && number(*value).is_some();
    let of = |bounds: &Bounds| [bounds.x, bounds.y, bounds.width, bounds.height].iter().any(is_past);
    let label = |label: &Option<Option<Bounds>>| label.as_ref().and_then(Option::as_ref).is_some_and(of);
    let is_far = of(&diagram.page)
        || diagram.shapes.iter().any(|shape| of(&shape.bounds) || label(&shape.label))
        || diagram.edges.iter().any(|edge| edge.points.iter().any(|(x, y)| is_past(x) || is_past(y)) || label(&edge.label));
    if is_far { Err(limit.refusal()) } else { Ok(()) }
}

/// `number` with a comma before each group of three digits.
fn grouped(number: usize) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && digits.len().saturating_sub(at).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/bpmn/src/write/limits/tests.rs"]
mod tests;
