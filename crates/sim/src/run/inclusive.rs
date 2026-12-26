//! The inclusive join: it goes on when no token of its instance can still bring what it lacks.

mod ahead;

pub(super) use ahead::Ahead;

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use super::plan::Plan;
use super::slots::Place;
use super::state::State;
use super::{Ended, Limit, joins};
use crate::ids::{FlowId, NodeId, Position as _};
use crate::limits::MAX_EVENTS;

/// What the inclusive joins of a run go by.
///
/// The spec has every join asked after each event. A join that a token holds stays as it is while that token does, so this keeps one spot that holds
/// each join, and only a change there or at the join itself has it asked again. It asks spots and not tokens: ten thousand tokens at one element are
/// one look.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Inclusive {
    /// Beside each element whether an inclusive join stands in its process or sub-process. For the others nothing is kept here.
    watched: Vec<bool>,
    /// How many tokens of an instance are at a spot, by the number of the instance. No count is 0.
    crowd: BTreeMap<(NonZeroU32, Spot), u32>,
    /// The spot that holds a join.
    held: BTreeMap<(NonZeroU32, NodeId), Spot>,
    /// The same from the other side: the joins that a spot holds, each with the instance.
    holds: BTreeMap<(NonZeroU32, Spot, NodeId), Place>,
    /// The joins that are to be asked, by the numbers of their instances and in the model's order, each with the instance.
    asked: BTreeMap<(NonZeroU32, NodeId), Place>,
}

/// Where the paths of a token begin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Spot {
    /// It is on its way along the flow.
    Flow(FlowId),
    /// It is at the element, or comes to it from where an instance begins or over a link.
    Node(NodeId),
}

impl Inclusive {
    pub(super) fn new(plan: &Plan) -> Self {
        let scopes: BTreeSet<_> = plan.ahead.joins().filter_map(|id| plan.node(id)).map(|node| node.scope()).collect();
        Self {
            watched: plan.model.nodes.iter().map(|node| scopes.contains(&node.scope())).collect(),
            crowd: BTreeMap::new(),
            held: BTreeMap::new(),
            holds: BTreeMap::new(),
            asked: BTreeMap::new(),
        }
    }

    /// Whether tokens at `node` can matter to an inclusive join.
    pub(super) fn watches(&self, node: NodeId) -> bool {
        self.watched.get(node.at()).copied().unwrap_or(false)
    }

    /// A token went from one spot to another, or began at one, or ended. A spot goes with the number of the instance.
    pub(super) fn moved(&mut self, from: Option<(NonZeroU32, Spot)>, to: Option<(NonZeroU32, Spot)>) {
        if let Some(to) = to {
            *self.crowd.entry(to).or_default() += 1;
        }
        let Some((instance, spot)) = from else { return };
        let Some(count) = self.crowd.get_mut(&(instance, spot)) else { return };
        *count = count.saturating_sub(1);
        if *count > 0 {
            return;
        }
        self.crowd.remove(&(instance, spot));
        let free = self.holds.extract_if((instance, spot, NodeId(0))..=(instance, spot, NodeId(u32::MAX)), |_, _| true);
        for ((_, _, join), scope) in free {
            self.held.remove(&(instance, join));
            self.asked.insert((instance, join), scope);
        }
    }

    /// A token has come to an empty flow of `join`, or the join went on and has tokens left: it is to be asked.
    pub(super) fn ask(&mut self, instance: NonZeroU32, join: NodeId, scope: Place) {
        self.asked.insert((instance, join), scope);
    }

    /// The tokens that waited at the joins of an instance have ended.
    pub(super) fn forget(&mut self, instance: NonZeroU32) {
        let (first, last) = (NodeId(0), NodeId(u32::MAX));
        self.asked.extract_if((instance, first)..=(instance, last), |_, _| true).for_each(drop);
        self.held.extract_if((instance, first)..=(instance, last), |_, _| true).for_each(drop);
        self.holds.extract_if((instance, Spot::Flow(FlowId(0)), first)..=(instance, Spot::Node(last), last), |_, _| true).for_each(drop);
    }

    /// Takes the first join to be asked behind `last`, or the first of all.
    fn next(&mut self, last: Option<(NonZeroU32, NodeId)>) -> Option<(NonZeroU32, NodeId, Place)> {
        let next = match last {
            Some((instance, join)) => self.asked.range((instance, NodeId(join.0.saturating_add(1)))..).next(),
            None => self.asked.first_key_value(),
        };
        let ((instance, join), scope) = next.map(|(key, scope)| (*key, *scope))?;
        self.asked.remove(&(instance, join));
        Some((instance, join, scope))
    }

    /// The spot that held `join` holds it no more, or is asked anew.
    fn release(&mut self, instance: NonZeroU32, join: NodeId) -> Option<Spot> {
        let spot = self.held.remove(&(instance, join))?;
        self.holds.remove(&(instance, spot, join));
        Some(spot)
    }

    /// Whether a token of the instance is at `spot`.
    fn is_at(&self, instance: NonZeroU32, spot: Spot) -> bool {
        self.crowd.contains_key(&(instance, spot))
    }

    /// The spots of the tokens of an instance.
    fn spots(&self, instance: NonZeroU32) -> impl Iterator<Item = Spot> {
        self.crowd.range((instance, Spot::Flow(FlowId(0)))..=(instance, Spot::Node(NodeId(u32::MAX)))).map(|((_, spot), _)| *spot)
    }
}

/// Asks the inclusive joins at which something has changed, and lets those go on that nothing holds.
///
/// It goes in rounds. A round takes the instances in the order in which they began and the joins of each in the model's order, and another follows
/// until no join goes on. A join that is not asked is held, so to pass over it is what looking at it would come to.
pub(super) fn settle(plan: &Plan, state: &mut State) {
    let mut last = None;
    while state.end.how().is_none() {
        let Some((instance, join, scope)) = state.inclusive.next(last) else {
            if last.take().is_none() {
                return;
            }
            continue;
        };
        last = Some((instance, join));
        if !is_held(plan, state, (instance, join, scope)) {
            joins::goes_on(plan, state, scope, join);
        }
    }
}

/// Whether a token of the instance holds the join. The spot that did so last is looked at first. Each look counts as an event towards the limit of
/// the run, which ends when there are too many.
fn is_held(plan: &Plan, state: &mut State, (instance, join, scope): (NonZeroU32, NodeId, Place)) -> bool {
    let filled = plan.ahead.filled(join, state.joins.flows(scope, join));
    let last = state.inclusive.release(instance, join).filter(|spot| state.inclusive.is_at(instance, *spot));
    let mut holder = None;
    let mut looked = 0;
    for spot in last.into_iter().chain(state.inclusive.spots(instance)) {
        if state.events + looked >= MAX_EVENTS {
            state.end.set(Ended::Limit(Limit::Events));
            break;
        }
        looked += 1;
        if spot != Spot::Node(join) && plan.ahead.holds(&plan.model, spot, join, &filled) {
            holder = Some(spot);
            break;
        }
    }
    state.events += looked;
    if let Some(spot) = holder {
        state.inclusive.held.insert((instance, join), spot);
        state.inclusive.holds.insert((instance, spot, join), scope);
    }
    holder.is_some() || state.end.how().is_some()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/run/inclusive/tests.rs"]
mod tests;
