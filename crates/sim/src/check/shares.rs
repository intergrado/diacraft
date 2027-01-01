//! How likely a token is to leave an element along each of its flows.

use crate::graph::Graph;
use crate::ids::{FlowId, NodeId, Position as _};
use crate::model::{Flow, FlowRule, Gateway, Kind, Model};
use crate::scenario::Scenario;
use crate::tally;

/// The share of tokens for each sequence flow that leaves `node`, in the model's order.
///
/// After an exclusive, inclusive or event-based gateway, a flow with a probability has that, and the flows without one share what is left equally.
/// The set ones of an inclusive gateway may add up to more than 1, and nothing is left then. After any other element a flow that is always taken has
/// 1, and those with a condition share as after an inclusive gateway. Every share is from 0 to 1, whatever the scenario holds.
#[must_use]
pub fn shares(model: &Model, scenario: &Scenario, node: NodeId) -> Vec<f64> {
    let flows = model.flows.iter().enumerate().filter(|(_, flow)| flow.from == node);
    shares_of(model, scenario, node, flows.map(|(at, _)| FlowId::of(at)))
}

/// The shares of [`shares`], for a caller that has the graph of the model.
pub(crate) fn shares_on(graph: &Graph, model: &Model, scenario: &Scenario, node: NodeId) -> Vec<f64> {
    shares_of(model, scenario, node, graph.outgoing(node).iter().copied())
}

/// Whether the probability of `flow`, which leaves an element of kind `kind`, is read at all.
pub(super) fn takes_probability(kind: &Kind, flow: &Flow) -> bool {
    match kind {
        Kind::Gateway(Gateway::Exclusive | Gateway::Inclusive | Gateway::Event) => true,
        Kind::Gateway(Gateway::Parallel) => false,
        _ => flow.rule != FlowRule::Always,
    }
}

/// The shares of `flows`, which leave `node`.
fn shares_of(model: &Model, scenario: &Scenario, node: NodeId, flows: impl Iterator<Item = FlowId>) -> Vec<f64> {
    let Some(kind) = model.node(node).map(|node| &node.kind) else { return Vec::new() };
    let shared: Vec<Option<Option<f64>>> = flows
        .map(|id| {
            tally::step();
            let takes = model.flows.get(id.at()).is_some_and(|flow| takes_probability(kind, flow));
            takes.then(|| scenario.flows.get(id.at()).copied().flatten())
        })
        .collect();
    given(&shared)
}

/// The shares of flows, for each what is asked of it: nothing for one that is always taken, and else its probability, `None` for one that has none.
fn given(shared: &[Option<Option<f64>>]) -> Vec<f64> {
    let set: f64 = shared.iter().flatten().flatten().copied().map(held).sum();
    let open = shared.iter().flatten().filter(|share| share.is_none()).fold(0.0, |open, _| open + 1.0);
    let rest = if open > 0.0 { held((1.0 - set) / open) } else { 0.0 };
    shared.iter().map(|share| share.map_or(1.0, |set| set.map_or(rest, held))).collect()
}

/// `share` between 0 and 1, and 0 for what is no number.
fn held(share: f64) -> f64 {
    if share > 0.0 { share.min(1.0) } else { 0.0 }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/check/shares/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/sim/src/check/shares/kani_proofs.rs"]
mod kani_proofs;
