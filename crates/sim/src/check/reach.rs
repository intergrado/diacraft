//! Which elements a token can come to.

use super::findings::Findings;
use super::subject::Subject;
use super::{FindingKind, Place};
use crate::ids::{NodeId, Position as _};
use crate::level::Level;
use crate::model::Kind;
use crate::tally;
use crate::words::{element, element_first};

/// Every element that no way leads to, and every event on an edge that nothing makes happen: nobody sends to it, and it has no probability and no
/// time that this level reads.
pub(super) fn check(subject: &Subject, found: &mut Findings) {
    let reads_times = subject.level >= Level::Time;
    let lacks = if reads_times { "no time and no probability" } else { "no probability" };
    for (id, node, data) in subject.each().filter(|(_, node, _)| matches!(node.kind, Kind::Boundary { .. })) {
        let has_value = data.probability.is_some() || (reads_times && data.time.is_some());
        if !(has_value || subject.graph.has_sender(id) || subject.graph.takes_error(id)) {
            found.warns(Place::Node(id), FindingKind::NeverHappens, format!("{} has {lacks}. It never happens.", element_first(node)));
        }
    }
    // Without a start nothing is reached, and that is said once for the whole.
    if subject.graph.entries(None).is_empty() {
        return;
    }
    let reached = reached(subject);
    for (id, node, _) in subject.each() {
        if !is_marked(&reached, id) {
            found.warns(Place::Node(id), FindingKind::NotReached, format!("No token can reach {}.", element(node)));
        }
    }
}

/// The elements that a way leads to from where a process begins: along sequence flows, over a link, into a sub-process and out by an event on an
/// edge. What the simulation does not run counts as reached, for a finding of its own says so, and nobody knows what a token would do there. The walk
/// goes by a list.
fn reached(subject: &Subject) -> Vec<bool> {
    let graph = subject.graph;
    let mut marks = vec![false; subject.model.nodes.len()];
    let mut next = Vec::new();
    mark(&mut marks, &mut next, graph.entries(None).iter().copied());
    mark(&mut marks, &mut next, subject.each().filter(|(_, node, _)| matches!(node.kind, Kind::Unsupported(_))).map(|(id, ..)| id));
    while let Some(id) = next.pop() {
        tally::step();
        mark(&mut marks, &mut next, graph.outgoing(id).iter().filter_map(|flow| subject.model.flows.get(flow.at())).map(|flow| flow.to));
        mark(&mut marks, &mut next, graph.entries(Some(id)).iter().chain(graph.boundaries(id)).copied().chain(graph.link_target(id)));
    }
    marks
}

/// Marks each of `ids` that has no mark, and puts it on the list `next`.
fn mark(marks: &mut [bool], next: &mut Vec<NodeId>, ids: impl Iterator<Item = NodeId>) {
    for id in ids {
        tally::step();
        if let Some(mark) = marks.get_mut(id.at()).filter(|mark| !**mark) {
            *mark = true;
            next.push(id);
        }
    }
}

fn is_marked(marks: &[bool], id: NodeId) -> bool {
    marks.get(id.at()).copied().unwrap_or(false)
}
