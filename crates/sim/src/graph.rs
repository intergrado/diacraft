//! The model with its neighbours: made once by the check, and kept by the run.

mod build;
mod errors;
mod lists;
mod named;
mod soundness;
mod targets;

use crate::check::Refusal;
use crate::ids::{FlowId, NodeId, Position as _};
use crate::model::Model;
use crate::tally;
use lists::Lists;
use named::Named;
use targets::Targets;

/// Who stands next to whom. Every list keeps the model's order, and all lists of a kind share one allocation.
///
/// A graph is made of a sound model alone: every reference leads somewhere, no parents go in a circle, and a flow never leaves its scope.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Graph {
    incoming: Lists<FlowId>,
    outgoing: Lists<FlowId>,
    /// By [`place_of`], as `entries` is.
    children: Lists<NodeId>,
    entries: Lists<NodeId>,
    boundaries: Lists<NodeId>,
    links: Named,
    sends: Targets,
    has_sender: Vec<bool>,
    takes_error: Vec<bool>,
}

impl Graph {
    /// The graph of `model`.
    ///
    /// # Errors
    /// The model is over a limit, or something in it refers to what is not there or cannot be.
    pub(crate) fn new(model: &Model) -> Result<Self, Refusal> {
        soundness::within_limits(model)?;
        soundness::references(model)?;
        let nodes = model.nodes.len();
        let children = Lists::new(nodes + 1, model.each_node().map(|(id, node)| (place_of(node.parent), id)));
        soundness::nesting(model, &children)?;
        soundness::scopes(model)?;
        let incoming = Lists::new(nodes, build::flows_by(model, |flow| flow.to));
        let outgoing = Lists::new(nodes, build::flows_by(model, |flow| flow.from));
        let boundaries = Lists::new(nodes, build::boundaries(model));
        let links = Named::links(model);
        let signals = Named::signals(model);
        let entries = build::entries(model, &incoming);
        let has_sender = build::has_sender(model, &signals);
        let sends = Targets::new(model, &signals);
        let takes_error = errors::caught(model, &boundaries);
        Ok(Self { incoming, outgoing, children, entries, boundaries, links, sends, has_sender, takes_error })
    }

    /// The sequence flows that lead to `node`.
    pub(crate) fn incoming(&self, node: NodeId) -> &[FlowId] {
        self.incoming.of(node.at())
    }

    /// The sequence flows that leave `node`.
    pub(crate) fn outgoing(&self, node: NodeId) -> &[FlowId] {
        self.outgoing.of(node.at())
    }

    /// What stands in the sub-process `parent`, or at the top level of all processes.
    pub(crate) fn children(&self, parent: Option<NodeId>) -> &[NodeId] {
        self.children.of(place_of(parent))
    }

    /// Where tokens begin. At the top level of all processes: every start event, and every activity without an incoming flow. In
    /// a sub-process: its start events, or where it has none, what has no incoming flow and is neither an event on an edge nor one that catches a
    /// link.
    pub(crate) fn entries(&self, parent: Option<NodeId>) -> &[NodeId] {
        self.entries.of(place_of(parent))
    }

    /// The events on the edge of `node`.
    pub(crate) fn boundaries(&self, node: NodeId) -> &[NodeId] {
        self.boundaries.of(node.at())
    }

    /// Who hears of it when a token leaves `node`: the targets of its message flows, and for a thrown signal every start event, catching event and
    /// event on an edge of that name in any process.
    pub(crate) fn sends_to(&self, node: NodeId) -> &[NodeId] {
        self.sends.of(node)
    }

    /// How many of those are the targets of message flows. They stand first, and the others hear the signal.
    pub(crate) fn messages_of(&self, node: NodeId) -> usize {
        self.sends.messages_of(node)
    }

    /// Whether some other element of the model sends to `node`, in the sense of [`sends_to`](Self::sends_to).
    pub(crate) fn has_sender(&self, node: NodeId) -> bool {
        self.has_sender.get(node.at()).copied().unwrap_or(false)
    }

    /// Whether an error end event makes the error event `node` happen, which stands on the edge of a sub-process around it.
    pub(crate) fn takes_error(&self, node: NodeId) -> bool {
        self.takes_error.get(node.at()).copied().unwrap_or(false)
    }

    /// Where a token goes from the thrown link event `node`: to the one catching event of its name in the same scope. `None` when there is none or
    /// when there are several.
    pub(crate) fn link_target(&self, node: NodeId) -> Option<NodeId> {
        if let [target] = self.link_catchers(node) { Some(*target) } else { None }
    }

    /// Every event that catches the link that `node` throws.
    pub(crate) fn link_catchers(&self, node: NodeId) -> &[NodeId] {
        tally::step();
        self.links.of(node)
    }
}

/// The key of a scope in the lists of children and entries: 0 for the top level, and after it one for each element.
fn place_of(parent: Option<NodeId>) -> usize {
    parent.map_or(0, |parent| parent.at() + 1)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/sim/src/graph/tests.rs"]
mod tests;
