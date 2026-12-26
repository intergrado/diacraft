//! Which flows a token takes out of each element.

use crate::check::shares_on;
use crate::graph::Graph;
use crate::ids::{FlowId, NodeId, Position as _};
use crate::model::{FlowRule, Gateway, Kind, Model, Node};
use crate::random::{Draws, Use};
use crate::scenario::Scenario;
use crate::tally;

/// The way out of every element, worked out once, so that a choice among thousands of flows does not add up their shares for each token.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Ways {
    nodes: Vec<Way>,
}

/// How the flows out of one element are taken. Each list is as long as the element's outgoing flows and in their order.
#[derive(Clone, Debug, PartialEq)]
enum Way {
    /// All of them.
    Every,
    /// One, by one draw against the running sums of the shares. `last` is the last flow with a share, for what rounding leaves.
    One { sums: Vec<f64>, last: usize },
    /// Each as it says. When none that draws is taken, `spare` is.
    Each { takes: Vec<Take>, spare: Option<usize> },
}

/// How one flow of several is taken.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Take {
    Always,
    /// When a draw is below its share.
    Draws(f64),
    /// Only when no other that draws is taken: the default flow.
    InNeed,
}

impl Ways {
    pub(super) fn new(model: &Model, scenario: &Scenario, graph: &Graph) -> Self {
        let nodes = model.each_node().map(|(id, node)| way(node, model, graph.outgoing(id), &shares_on(graph, model, scenario, id))).collect();
        Self { nodes }
    }

    /// Adds the flows that the next token out of `node` takes to `taken`, in the model's order. `flows` are the flows out of it.
    pub(super) fn choose(&self, node: NodeId, flows: &[FlowId], draws: &mut Draws, taken: &mut Vec<FlowId>) {
        match self.nodes.get(node.at()) {
            None => {}
            Some(Way::Every) => taken.extend_from_slice(flows),
            Some(Way::One { sums, last }) => {
                if flows.is_empty() {
                    return;
                }
                let drawn = draws.share(node, Use::Choice);
                let at = sums.partition_point(|sum| *sum <= drawn);
                taken.extend(flows.get(at).or_else(|| flows.get(*last)));
            }
            Some(Way::Each { takes, spare }) => {
                let mut in_need = true;
                for (flow, take) in flows.iter().zip(takes) {
                    tally::step();
                    let is_drawn = matches!(take, Take::Draws(share) if draws.share(node, Use::Choice) < *share);
                    in_need &= !is_drawn;
                    if is_drawn || *take == Take::Always {
                        taken.push(*flow);
                    }
                }
                if let Some(spare) = spare.filter(|_| in_need).and_then(|at| flows.get(at)) {
                    taken.insert(taken.partition_point(|flow| flow < spare), *spare);
                }
            }
        }
    }
}

/// The way out of `node` along `flows`, whose shares are `shares`.
fn way(node: &Node, model: &Model, flows: &[FlowId], shares: &[f64]) -> Way {
    let rules = || flows.iter().map(|flow| model.flows.get(flow.at()).map_or(FlowRule::Always, |flow| flow.rule));
    let by_rule = |always: fn(f64) -> Take| {
        let takes = rules().zip(shares).map(|(rule, share)| match rule {
            FlowRule::Always => always(*share),
            FlowRule::Condition => Take::Draws(*share),
            FlowRule::Default => Take::InNeed,
        });
        each(takes.collect())
    };
    match node.kind {
        Kind::Gateway(Gateway::Exclusive | Gateway::Event) => {
            let sums = shares.iter().scan(0.0, |sum, share| {
                *sum += share;
                Some(*sum)
            });
            Way::One { sums: sums.collect(), last: shares.iter().rposition(|share| *share > 0.0).unwrap_or(0) }
        }
        Kind::Gateway(Gateway::Inclusive) => by_rule(Take::Draws),
        Kind::Activity(_) | Kind::SubProcess(_) if rules().any(|rule| rule != FlowRule::Always) => by_rule(|_| Take::Always),
        _ => Way::Every,
    }
}

/// Flows that are taken each as it says. In need the default flow is taken; without one the most probable, the first of equals, unless a flow that is
/// always taken gives the token a way.
fn each(takes: Vec<Take>) -> Way {
    let default = takes.iter().position(|take| *take == Take::InNeed);
    let spare = default.or_else(|| {
        let mut most: Option<(usize, f64)> = None;
        for (at, take) in takes.iter().enumerate() {
            let Take::Draws(share) = take else { return None };
            if most.is_none_or(|(_, most)| *share > most) {
                most = Some((at, *share));
            }
        }
        most.map(|(at, _)| at)
    });
    Way::Each { takes, spare }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/run/ways/tests.rs"]
mod tests;
