//! What ends more than its own token: a terminate end event, an error, and an event that interrupts.

use std::cmp::Reverse;

use super::leave::{self, Next};
use super::plan::Plan;
use super::slots::Place;
use super::state::State;
use super::token::Doing;
use super::{boundary, enter};
use crate::pools::Pools;
use crate::tally;

/// Ends every token of the instance `scope` but `but`, and those of all instances inside. It looks at them alone, and never at the rest of the run.
///
/// Nobody inside starts any more. Those that wait for resources leave first, the last to ask first, so that none of them comes to the head of a
/// queue. Then those at work give back what they hold, the first to ask first. After each of these steps others outside may start.
pub(super) fn ends_all(plan: &Plan, state: &mut State, scope: Place, but: Option<Place>) {
    let tokens = tokens_in(state, scope, but);
    let (mut waiting, mut working) = (Vec::new(), Vec::new());
    for place in &tokens {
        let Some(request) = state.pools.asked_before(enter::ticket(*place)) else { continue };
        match state.live.token(*place).map(|token| token.doing) {
            Some(Doing::Asks { .. }) => waiting.push((request, *place)),
            _ => working.push((request, *place)),
        }
    }
    waiting.sort_unstable_by_key(|(request, _)| Reverse(*request));
    working.sort_unstable_by_key(|(request, _)| *request);
    for (_, place) in waiting.into_iter().chain(working) {
        enter::gives_up(plan, state, place, Pools::leave);
    }
    for place in tokens {
        state.takes_away(place);
        state.stops_waiting(place);
        boundary::is_over(plan, state, place);
        state.ends(place);
    }
}

/// The token at `place` does no more what it did at its activity: it leaves its queues or gives back what it holds, and what lives in its sub-process
/// ends.
pub(super) fn lets_go(plan: &Plan, state: &mut State, place: Place) {
    let Some(doing) = state.live.token(place).map(|token| token.doing) else { return };
    state.takes_away(place);
    match doing {
        Doing::Receives { .. } => {
            state.stops_waiting(place);
        }
        Doing::Asks { .. } | Doing::Works => enter::gives_up(plan, state, place, Pools::leave),
        Doing::Inside(scope) => ends_all(plan, state, scope, None),
        _ => {}
    }
}

/// The token at `place` came to an error end event. The nearest sub-process around it that has an error event on its edge is interrupted, and its
/// token comes back with that event. All between the two ends. Without such an event the whole instance at the top ends.
pub(super) fn fails(plan: &Plan, state: &mut State, place: Place) -> Option<Next> {
    let mut scope = state.live.token(place)?.scope;
    while let Some(outer) = state.live.scope(scope)?.outer {
        let around = state.live.token(outer)?;
        if let Some(event) = plan.edges.error_on(around.node) {
            lets_go(plan, state, outer);
            return Some((outer, Some(event)));
        }
        scope = around.scope;
    }
    let whole = state.live.scope(scope)?.clone();
    ends_all(plan, state, scope, None);
    leave::is_complete(state, &whole);
    None
}

/// The tokens of the instance `scope` but `but`, and those of all instances inside. No join waits for any of them from here on.
fn tokens_in(state: &mut State, scope: Place, but: Option<Place>) -> Vec<Place> {
    let (mut scopes, mut tokens) = (vec![scope], Vec::new());
    while let Some(scope) = scopes.pop() {
        let Some((number, mut next)) = state.live.scope(scope).map(|scope| (scope.number, scope.first)) else { continue };
        state.joins.forget(scope);
        state.inclusive.forget(number);
        while let Some((place, token)) = next.and_then(|place| Some((place, state.live.token(place)?))) {
            tally::step();
            next = token.after;
            if let Doing::Inside(inside) = token.doing {
                scopes.push(inside);
            }
            if but != Some(place) {
                tokens.push(place);
            }
        }
    }
    tokens
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/run/terminate/tests.rs"]
mod tests;
