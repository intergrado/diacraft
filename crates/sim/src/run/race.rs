//! The race after an event gateway: the first event to happen takes the token.

use std::collections::{BTreeMap, BTreeSet};

use super::plan::Plan;
use super::slots::Place;
use super::state::State;
use super::token::Doing;
use super::{enter, leave, messages};
use crate::ids::{FlowId, NodeId};
use crate::model::{Gateway, Kind};
use crate::tally;
use crate::time::Ticks;

/// The event gateways at which events race, with what follows them.
///
/// Events race from the level of times on, when each element after the gateway has a sender or is an event with a time. After any other event gateway
/// a flow is drawn, as after an exclusive one.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Races {
    after: BTreeMap<NodeId, Vec<Racer>>,
    /// The gateways before each element that has a sender.
    before: BTreeMap<NodeId, Vec<NodeId>>,
}

/// An element after an event gateway, and the first flow that leads there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Racer {
    flow: FlowId,
    node: NodeId,
    /// It happens when a message or a signal comes, else when its time is over.
    has_sender: bool,
}

impl Races {
    pub(super) fn new(plan: &Plan) -> Self {
        let mut races = Self::default();
        if !plan.reads_times() {
            return races;
        }
        for (gateway, _) in plan.model.each_node().filter(|(_, node)| node.kind == Kind::Gateway(Gateway::Event)) {
            let Some(racers) = racers(plan, gateway).filter(|racers| !racers.is_empty()) else { continue };
            for racer in racers.iter().filter(|racer| racer.has_sender) {
                races.before.entry(racer.node).or_default().push(gateway);
            }
            races.after.insert(gateway, racers);
        }
        races
    }

    /// The gateways at which events race.
    pub(super) fn gateways(&self) -> Vec<NodeId> {
        self.after.keys().copied().collect()
    }

    /// Whether events race after `gateway`.
    pub(super) fn are_after(&self, gateway: NodeId) -> bool {
        self.after.contains_key(&gateway)
    }

    /// The gateways at which a token waits for a message or a signal that comes to `node`.
    pub(super) fn before(&self, node: NodeId) -> &[NodeId] {
        self.before.get(&node).map_or(&[], Vec::as_slice)
    }
}

/// The token at `place` comes to `gateway`, after which events race. A message that is there already wins at once, by the first flow that has one.
/// Else the token waits. The times are drawn in any case, so that a message changes no later draw. Of the deadlines only the first one stands in the
/// queue, for no other can win.
pub(super) fn begins(plan: &Plan, state: &mut State, place: Place, gateway: NodeId) {
    let Some(racers) = plan.races.after.get(&gateway) else { return };
    let mut first: Option<(Ticks, u64, FlowId)> = None;
    for racer in racers.iter().filter(|racer| !racer.has_sender) {
        tally::step();
        let at = state.now.later(enter::drawn(plan, state, racer.node));
        let number = state.queue.numbers(1);
        if first.is_none_or(|(soonest, ..)| at < soonest) {
            first = Some((at, number, racer.flow));
        }
    }
    let Some(case) = state.live.case_of(place) else { return };
    let kept = racers.iter().find(|racer| racer.has_sender && state.cases.take(case, racer.node));
    if let Some(racer) = kept {
        goes_by(plan, state, place, racer.flow);
        return;
    }
    state.waits(place, Doing::Races(first.map(|(.., flow)| flow)));
    if let Some((at, number, _)) = first {
        state.puts_deadline(place, (at, number));
    }
}

/// A message or a signal comes to `node`, and the token at `place`, which waits at an event gateway before it, goes there.
pub(super) fn is_won_at(plan: &Plan, state: &mut State, place: Place, node: NodeId) {
    let Some(gateway) = state.live.token(place).map(|token| token.node) else { return };
    let racer = plan.races.after.get(&gateway).and_then(|racers| racers.iter().find(|racer| racer.node == node));
    if let Some(racer) = racer {
        goes_by(plan, state, place, racer.flow);
    }
}

/// The first of the times after the gateway is over for the token at `place`.
pub(super) fn is_due(plan: &Plan, state: &mut State, place: Place) {
    if let Some(Doing::Races(Some(flow))) = state.stops_waiting(place) {
        goes_by(plan, state, place, flow);
    }
}

/// What follows `gateway`, each element once. `None` when one of them can never win.
fn racers(plan: &Plan, gateway: NodeId) -> Option<Vec<Racer>> {
    let (mut racers, mut seen) = (Vec::new(), BTreeSet::new());
    for flow in plan.graph.outgoing(gateway) {
        let node = plan.to(*flow)?;
        if !seen.insert(node) {
            continue;
        }
        let is_event = matches!(plan.node(node)?.kind, Kind::Catch(_));
        let has_sender = if is_event { plan.graph.has_sender(node) } else { plan.receives(node) };
        if !has_sender && !(is_event && plan.time(node).is_some()) {
            return None;
        }
        racers.push(Racer { flow: *flow, node, has_sender });
    }
    Some(racers)
}

/// The token at `place` goes from its gateway along `flow` to the event that has won, all in this event of the run. It waits at the gateway no more.
fn goes_by(plan: &Plan, state: &mut State, place: Place, flow: FlowId) {
    let (Some(gateway), Some(case)) = (state.live.token(place).map(|token| token.node), state.live.case_of(place)) else { return };
    state.book.started(gateway, state.now, Ticks::ZERO);
    leave::is_done(state, place);
    messages::sends(plan, state, gateway, case);
    state.goes_along(plan, place, flow);
    enter::has_won(plan, state, place);
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/run/race/tests.rs"]
mod tests;
