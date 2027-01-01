//! Messages and signals: who sends them, and what happens where they come.

use std::iter;

use super::plan::Plan;
use super::queue::Event;
use super::slots::Place;
use super::state::State;
use super::token::Doing;
use super::{arrivals, boundary, enter, race};
use crate::ids::NodeId;
use crate::model::Kind;

/// A token of `case` leaves `node`, which sends its messages and then throws its signal. Each comes to its element in an event of its own.
pub(super) fn sends(plan: &Plan, state: &mut State, node: NodeId, case: u32) {
    // An element has at most 8,000 message flows, and 5,000 elements hear a signal.
    let left = u16::try_from(plan.graph.sends_to(node).len()).unwrap_or(u16::MAX);
    if left > 0 {
        state.cases.hold(case);
        state.queue.put(state.now, Event::Sends { from: node, case, left });
    }
}

/// The next of the last `left` messages and signals that `from` sent in `case` comes to its element.
pub(super) fn comes(plan: &Plan, state: &mut State, from: NodeId, case: u32, left: u16) {
    let targets = plan.graph.sends_to(from);
    let at = targets.len().saturating_sub(usize::from(left));
    if let Some(node) = targets.get(at) {
        comes_to(plan, state, *node, case, at >= plan.graph.messages_of(from));
    }
    if left <= 1 {
        state.cases.let_go(case);
    }
}

/// A message or a signal of `case` comes to `node`. A message flow to an element that waits for none is there for the reader.
fn comes_to(plan: &Plan, state: &mut State, node: NodeId, case: u32, is_signal: bool) {
    let Some(element) = plan.node(node) else { return };
    match element.kind {
        Kind::Start(_) if element.parent.is_none() => arrivals::is_sent_for(plan, state, node, case),
        Kind::Catch(_) if plan.graph.has_sender(node) => wakes(plan, state, node, case, is_signal),
        Kind::Activity(_) | Kind::SubProcess(_) if plan.receives(node) => wakes(plan, state, node, case, is_signal),
        Kind::Boundary { on, .. } => boundary::hears(plan, state, on, node, case, is_signal),
        _ => {}
    }
}

/// A message goes to the token of `case` that has waited longest for one that comes to `node`, and a signal to every one. They wait there or at an
/// event gateway before it. With none there it is kept for the next one.
fn wakes(plan: &Plan, state: &mut State, node: NodeId, case: u32, is_signal: bool) {
    let waiting = &state.cases.waiting;
    let places = iter::once(node).chain(plan.races.before(node).iter().copied());
    let tokens = if is_signal {
        let mut tokens: Vec<(u32, Place)> = places.flat_map(|at| waiting.at(case, at)).collect();
        tokens.sort_unstable();
        tokens
    } else {
        places.filter_map(|at| waiting.at(case, at).next()).min().into_iter().collect()
    };
    if tokens.is_empty() {
        state.cases.keep(case, node);
    }
    for (_, place) in tokens {
        match state.stops_waiting(place) {
            Some(Doing::Waits) => enter::passes(plan, state, place, node),
            Some(Doing::Receives { takes }) => enter::asks(plan, state, place, node, takes),
            Some(Doing::Races(_)) => race::is_won_at(plan, state, place, node),
            _ => {}
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/run/messages/tests.rs"]
mod tests;
