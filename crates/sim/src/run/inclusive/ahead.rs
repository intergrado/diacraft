//! Which elements lie before which incoming flow of an inclusive join, worked out once before a run.

use std::collections::BTreeMap;

use super::Spot;
use crate::graph::Graph;
use crate::ids::{FlowId, NodeId, Position as _};
use crate::model::{Gateway, Kind, Model};
use crate::tally;

/// The bits of a word.
const BITS: usize = u64::BITS as usize;

/// For each element the flows into inclusive joins that a path from it leads to, as a set of bits.
///
/// A path goes along sequence flows, whatever their probabilities, out of the events on the edge of an element, and over a link. It does not pass the
/// join that it leads to. All sets together take 5 MB for the largest model.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::run) struct Ahead {
    /// The bit of each flow that leads into an inclusive join. Those of one join stand next to each other.
    bits: Vec<Option<usize>>,
    /// The first bit of each inclusive join, and the first one behind its last.
    joins: BTreeMap<NodeId, (usize, usize)>,
    /// How many words the set of one element takes.
    words: usize,
    /// The sets of all elements, one after the other.
    sets: Vec<u64>,
}

impl Ahead {
    pub(in crate::run) fn new(model: &Model, graph: &Graph) -> Self {
        let mut ahead = Self { bits: vec![None; model.flows.len()], ..Self::default() };
        let mut next = 0;
        for (id, _) in model.each_node().filter(|(id, node)| node.kind == Kind::Gateway(Gateway::Inclusive) && graph.incoming(*id).len() > 1) {
            let first = next;
            for flow in graph.incoming(id) {
                if let Some(bit) = ahead.bits.get_mut(flow.at()) {
                    *bit = Some(next);
                    next += 1;
                }
            }
            ahead.joins.insert(id, (first, next));
        }
        if next > 0 {
            ahead.words = next.div_ceil(BITS);
            ahead.sets = vec![0; ahead.words * model.nodes.len()];
            ahead.walk(model, graph);
        }
        ahead
    }

    /// Every inclusive join.
    pub(super) fn joins(&self) -> impl Iterator<Item = NodeId> {
        self.joins.keys().copied()
    }

    /// The set of those of `flows` that lead into `join`, for [`holds`](Self::holds).
    pub(super) fn filled(&self, join: NodeId, flows: impl Iterator<Item = FlowId>) -> Vec<u64> {
        let Some((from, to)) = self.joins.get(&join) else { return Vec::new() };
        let first = from / BITS;
        let mut set = vec![0; to.div_ceil(BITS) - first];
        for bit in flows.filter_map(|flow| self.bits.get(flow.at()).copied().flatten()) {
            tally::step();
            if let Some(word) = bit.checked_sub(first * BITS).and_then(|bit| set.get_mut(bit / BITS)) {
                *word |= 1 << (bit % BITS);
            }
        }
        set
    }

    /// Whether a token at `spot` holds `join`, on whose flows in `filled` tokens wait: a path from it leads to a flow without a token, and none to
    /// one that has some.
    pub(super) fn holds(&self, model: &Model, spot: Spot, join: NodeId, filled: &[u64]) -> bool {
        tally::step();
        let Some((from, to)) = self.joins.get(&join).copied() else { return false };
        let node = match spot {
            Spot::Node(node) => node,
            Spot::Flow(flow) => match model.flows.get(flow.at()) {
                // It is on its way to the join itself, and its flow is all that it reaches.
                Some(way) if way.to == join => {
                    let bit = self.bits.get(flow.at()).copied().flatten();
                    return bit.is_some_and(|bit| filled.get(bit / BITS - from / BITS).is_some_and(|word| word & (1 << (bit % BITS)) == 0));
                }
                Some(way) => way.to,
                None => return false,
            },
        };
        let mut leads_there = false;
        for (word, filled) in (from / BITS..).zip(filled) {
            let reached = self.sets.get(node.at() * self.words + word).copied().unwrap_or(0) & between(from, to, word);
            if reached & filled != 0 {
                return false;
            }
            leads_there |= reached != 0;
        }
        leads_there
    }

    /// Goes back from each flow into a join over all that lies before it. The walk goes by a list, and no element comes twice for one flow.
    fn walk(&mut self, model: &Model, graph: &Graph) {
        let mut throwers: BTreeMap<NodeId, Vec<NodeId>> = BTreeMap::new();
        for (id, target) in model.each_node().filter_map(|(id, _)| Some((id, graph.link_target(id)?))) {
            throwers.entry(target).or_default().push(id);
        }
        // Where the flows lead from. A token never goes along a flow out of an end event or of a thrown link.
        let before = |flow: &FlowId| {
            let from = model.flows.get(flow.at())?.from;
            let goes = !matches!(model.node(from)?.kind, Kind::End(_)) && graph.link_target(from).is_none();
            goes.then_some(from)
        };
        let mut open = Vec::new();
        for (join, (first, _)) in self.joins.clone() {
            for (bit, flow) in (first..).zip(graph.incoming(join)) {
                open.extend(before(flow));
                while let Some(node) = open.pop() {
                    tally::step();
                    if node == join || !self.mark(node, bit) {
                        continue;
                    }
                    open.extend(graph.incoming(node).iter().filter_map(before));
                    open.extend(throwers.get(&node).into_iter().flatten());
                    if let Some(Kind::Boundary { on, .. }) = model.node(node).map(|node| &node.kind) {
                        open.push(*on);
                    }
                }
            }
        }
    }

    /// Puts `bit` in the set of `node`, and says whether it was not there.
    fn mark(&mut self, node: NodeId, bit: usize) -> bool {
        let Some(word) = self.sets.get_mut(node.at() * self.words + bit / BITS) else { return false };
        let is_new = *word & (1 << (bit % BITS)) == 0;
        *word |= 1 << (bit % BITS);
        is_new
    }
}

/// The bits of the word `word` that stand from the bit `from` on and before the bit `to`.
fn between(from: usize, to: usize, word: usize) -> u64 {
    let up_to = |bit: usize| match bit.saturating_sub(word * BITS) {
        within if within < BITS => (1 << within) - 1,
        _ => u64::MAX,
    };
    up_to(to) & !up_to(from)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/sim/src/run/inclusive/ahead/tests.rs"]
mod tests;
