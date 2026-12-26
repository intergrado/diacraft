//! Who hears of it when a token leaves an element.

use super::lists::Lists;
use super::named::Named;
use crate::ids::{NodeId, Position as _};
use crate::model::Model;
use crate::tally;

/// The targets of the message flows and the signals of each element. Elements that throw the same signal and send nothing else share one list.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Targets {
    nodes: Vec<NodeId>,
    /// Where the list of each element starts and ends.
    spans: Vec<(usize, usize)>,
    /// How many of the list of each element are the targets of message flows.
    messages: Vec<usize>,
}

impl Targets {
    /// The targets in `model`, whose signals are `signals`.
    pub(super) fn new(model: &Model, signals: &Named) -> Self {
        let messages = Lists::new(model.nodes.len(), model.messages.iter().map(|message| (message.from.at(), message.to)));
        let catchers = signals.catchers();
        let mut nodes = catchers.all().to_vec();
        let spans = model
            .each_node()
            .map(|(id, _)| {
                tally::step();
                let (own, heard) = (messages.of(id.at()), signals.name_of(id));
                if own.is_empty() {
                    return heard.map_or((0, 0), |name| catchers.span(name));
                }
                let start = nodes.len();
                nodes.extend_from_slice(own);
                nodes.extend_from_slice(heard.map_or(&[], |name| catchers.of(name)));
                (start, nodes.len())
            })
            .collect();
        let messages = model.each_node().map(|(id, _)| messages.of(id.at()).len()).collect();
        Self { nodes, spans, messages }
    }

    /// The targets of `node`: those of its message flows, then those of its signal.
    pub(super) fn of(&self, node: NodeId) -> &[NodeId] {
        self.spans.get(node.at()).and_then(|(start, end)| self.nodes.get(*start..*end)).unwrap_or_default()
    }

    /// How many of the targets of `node` are those of its message flows.
    pub(super) fn messages_of(&self, node: NodeId) -> usize {
        self.messages.get(node.at()).copied().unwrap_or(0)
    }
}
