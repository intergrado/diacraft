//! The lists of a graph, worked out from a sound model.

use super::lists::Lists;
use super::named::Named;
use super::place_of;
use crate::ids::{FlowId, NodeId, Position as _};
use crate::model::{Flow, Kind, Model, Trigger};
use crate::tally;

/// Every sequence flow with the place of the end that `end` names.
pub(super) fn flows_by(model: &Model, end: impl Fn(&Flow) -> NodeId + Clone) -> impl Iterator<Item = (usize, FlowId)> + Clone {
    model.flows.iter().enumerate().map(move |(at, flow)| (end(flow).at(), FlowId::of(at)))
}

/// Every event on an edge with the place of what it stands on.
pub(super) fn boundaries(model: &Model) -> impl Iterator<Item = (usize, NodeId)> + Clone {
    model.each_node().filter_map(|(id, node)| if let Kind::Boundary { on, .. } = node.kind { Some((on.at(), id)) } else { None })
}

/// Where tokens begin in each scope, as [`Graph::entries`](super::Graph::entries) says.
pub(super) fn entries(model: &Model, incoming: &Lists<FlowId>) -> Lists<NodeId> {
    let mut starts = vec![false; model.nodes.len() + 1];
    for node in &model.nodes {
        tally::step();
        if let (Kind::Start(_), Some(has)) = (&node.kind, starts.get_mut(place_of(node.parent))) {
            *has = true;
        }
    }
    let begins = |id: NodeId| {
        let Some(node) = model.node(id) else { return false };
        let alone = || incoming.of(id.at()).is_empty();
        match (&node.kind, node.parent) {
            (Kind::Start(_), _) => true,
            (kind, None) => kind.is_work() && alone(),
            (Kind::Boundary { .. } | Kind::Catch(Trigger::Link(_)), Some(_)) => false,
            (_, parent) => !starts.get(place_of(parent)).copied().unwrap_or(false) && alone(),
        }
    };
    Lists::new(model.nodes.len() + 1, model.each_node().filter(|(id, _)| begins(*id)).map(|(id, node)| (place_of(node.parent), id)))
}

/// Which elements some other one sends to, by a message flow or a signal. A message flow from an element to itself brings it nothing.
pub(super) fn has_sender(model: &Model, signals: &Named) -> Vec<bool> {
    let mut has = signals.caught();
    for message in model.messages.iter().filter(|message| message.from != message.to) {
        tally::step();
        if let Some(mark) = has.get_mut(message.to.at()) {
            *mark = true;
        }
    }
    has
}
