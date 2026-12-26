//! The joins: tokens of several incoming flows become one.

use std::collections::BTreeMap;

use super::instances::Instances;
use super::leave;
use super::plan::Plan;
use super::slots::Place;
use super::state::State;
use super::token::Doing;
use crate::ids::{FlowId, NodeId};
use crate::model::{Gateway, Kind};
use crate::tally;
use crate::time::Ticks;

/// The tokens that wait at joins. It holds an entry for a flow only while a token waits there, so a join of thousands of flows costs an instance no
/// more than its tokens.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Joins {
    /// The first and the last of the tokens that wait on a flow, by their instance, the join and the flow. Each names the next one.
    waiting: BTreeMap<(Place, NodeId, FlowId), (Place, Place)>,
    /// How many flows of a join have a token, by the instance and the join.
    filled: BTreeMap<(Place, NodeId), usize>,
}

impl Joins {
    /// The flows of the join `node` on which tokens of the instance `scope` wait, in the model's order.
    pub(super) fn flows(&self, scope: Place, node: NodeId) -> impl Iterator<Item = FlowId> {
        self.waiting.range((scope, node, FlowId(0))..=(scope, node, FlowId(u32::MAX))).map(|((.., flow), _)| *flow)
    }

    /// The tokens of the instance `scope` have ended.
    pub(super) fn forget(&mut self, scope: Place) {
        let (first, last) = (NodeId(0), NodeId(u32::MAX));
        self.waiting.extract_if((scope, first, FlowId(0))..=(scope, last, FlowId(u32::MAX)), |_, _| true).for_each(drop);
        self.filled.extract_if((scope, first)..=(scope, last), |_, _| true).for_each(drop);
    }

    /// Puts `token` behind those that wait on `flow` in the instance `scope`. When it is the first there, it says how many flows of the join `node`
    /// now have one.
    fn add(&mut self, live: &mut Instances, scope: Place, node: NodeId, flow: FlowId, token: Place) -> Option<usize> {
        tally::step();
        if let Some((_, last)) = self.waiting.get_mut(&(scope, node, flow)) {
            if let Some(before) = live.token_mut(*last) {
                before.doing = Doing::Joins { next: Some(token) };
            }
            *last = token;
            return None;
        }
        self.waiting.insert((scope, node, flow), (token, token));
        let filled = self.filled.entry((scope, node)).or_default();
        *filled += 1;
        Some(*filled)
    }

    /// Takes the first token that waits on `flow` in the instance `scope`.
    fn take(&mut self, live: &Instances, scope: Place, node: NodeId, flow: FlowId) -> Option<Place> {
        tally::step();
        let (first, _) = self.waiting.get_mut(&(scope, node, flow))?;
        let token = *first;
        if let Some(Doing::Joins { next: Some(next) }) = live.token(token).map(|token| token.doing) {
            *first = next;
            return Some(token);
        }
        self.waiting.remove(&(scope, node, flow));
        if let Some(filled) = self.filled.get_mut(&(scope, node)) {
            *filled = filled.saturating_sub(1);
            if *filled == 0 {
                self.filled.remove(&(scope, node));
            }
        }
        Some(token)
    }
}

/// The token at `place` comes to a join by `flow`. A parallel join goes on when every incoming flow has a token. An inclusive one is asked at the end
/// of the event.
pub(super) fn comes(plan: &Plan, state: &mut State, place: Place, flow: FlowId) {
    state.does(place, Doing::Joins { next: None });
    let Some((node, scope)) = state.live.token(place).map(|token| (token.node, token.scope)) else { return };
    let Some(filled) = state.joins.add(&mut state.live, scope, node, flow, place) else { return };
    if plan.node(node).is_some_and(|node| node.kind == Kind::Gateway(Gateway::Inclusive)) {
        if let Some(instance) = state.live.scope(scope).map(|scope| scope.number) {
            state.inclusive.ask(instance, node, scope);
        }
    } else if filled == plan.graph.incoming(node).len() {
        goes_on(plan, state, scope, node);
    }
}

/// The first token of each flow that has one is done at the join `node` of the instance `scope`, and one of them goes on for all.
pub(super) fn goes_on(plan: &Plan, state: &mut State, scope: Place, node: NodeId) {
    let mut goes = None;
    let flows: Vec<FlowId> = state.joins.flows(scope, node).collect();
    for flow in flows {
        let Some(token) = state.joins.take(&state.live, scope, node, flow) else { continue };
        state.book.started(node, state.now, Ticks::ZERO);
        leave::is_done(state, token);
        if goes.is_some() {
            state.ends(token);
        } else {
            goes = Some(token);
        }
    }
    let is_inclusive = plan.node(node).is_some_and(|node| node.kind == Kind::Gateway(Gateway::Inclusive));
    if is_inclusive
        && state.joins.filled.contains_key(&(scope, node))
        && let Some(instance) = state.live.scope(scope).map(|scope| scope.number)
    {
        state.inclusive.ask(instance, node, scope);
    }
    if let Some(token) = goes {
        leave::goes_on(plan, state, token);
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/run/joins/tests.rs"]
mod tests;
