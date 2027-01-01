//! How a token leaves an element, and how it ends.

use std::mem;

use super::plan::Plan;
use super::scope::Scope;
use super::slots::Place;
use super::state::State;
use super::{boundary, messages, terminate};
use crate::ids::{NodeId, Position as _};
use crate::model::{Kind, Node, Trigger};

/// A token that is done at its element in the present event and goes on from there, and the event on the edge that interrupted it, if one did.
pub(super) type Next = (Place, Option<NodeId>);

/// The token at `place` is done at its element and goes on or ends.
pub(super) fn leaves(plan: &Plan, state: &mut State, place: Place) {
    follow(plan, state, Some((place, None)));
}

/// The event `by` on the edge has interrupted what the token at `place` did, and the token goes on from that event.
pub(super) fn leaves_by(plan: &Plan, state: &mut State, place: Place, by: NodeId) {
    follow(plan, state, Some((place, Some(by))));
}

/// Sends the token at `place` out of its element, where that is written down as done.
pub(super) fn goes_on(plan: &Plan, state: &mut State, place: Place) {
    let next = takes_its_way(plan, state, place);
    follow(plan, state, next);
}

/// Writes down that the token at `place` is done at its element.
pub(super) fn is_done(state: &mut State, place: Place) {
    if let Some(token) = state.live.token(place) {
        state.book.left(token.node, state.now, state.since(token.came));
    }
}

/// `scope` is over, in which no token lives any more.
pub(super) fn is_complete(state: &mut State, scope: &Scope) {
    if scope.outer.is_some() {
        return;
    }
    state.book.completed(scope.process, state.now, state.since(scope.began));
    if let Some(seen) = state.seen.get_mut(scope.process.at()) {
        seen.complete += 1;
    }
    state.cases.let_go(scope.case);
}

/// The token of `next` leaves its element. The token of a sub-process that is complete by it, or that its error interrupts, follows in the same
/// event, and so on outward.
fn follow(plan: &Plan, state: &mut State, mut next: Option<Next>) {
    while let Some((place, by)) = next {
        boundary::is_over(plan, state, place);
        match by.or_else(|| boundary::by_chance(plan, state, place)) {
            Some(event) => boundary::goes_out_by(state, place, event),
            None => is_done(state, place),
        }
        next = takes_its_way(plan, state, place);
    }
}

/// The token at `place` sends its messages, and then takes the first of the flows that are taken, and a new token of its instance each further one.
/// Without a flow it ends. When that completes a sub-process, the token that waits outside comes back.
fn takes_its_way(plan: &Plan, state: &mut State, place: Place) -> Option<Next> {
    let token = state.live.token(place)?;
    let (id, scope) = (token.node, token.scope);
    let case = state.live.scope(scope)?.case;
    messages::sends(plan, state, id, case);
    if let Some(target) = plan.graph.link_target(id) {
        state.send(place, target);
        return None;
    }
    let node = plan.node(id)?;
    if let Kind::End(trigger) = &node.kind {
        return comes_to_an_end(plan, state, place, node, trigger);
    }
    let mut taken = mem::take(&mut state.taken);
    plan.ways.choose(id, plan.graph.outgoing(id), &mut state.draws, &mut taken);
    let next = if let Some((first, further)) = taken.split_first() {
        state.send_along(plan, place, *first);
        for flow in further {
            if !state.may_make() {
                break;
            }
            if let Some(token) = state.make(scope, id) {
                state.send_along(plan, token, *flow);
            }
        }
        None
    } else {
        dies(state, place)
    };
    taken.clear();
    state.taken = taken;
    next
}

/// The token at `place` is at the end event `node`. A terminate end event takes all others of the instance with it, and an error goes outward to the
/// sub-process that takes it.
fn comes_to_an_end(plan: &Plan, state: &mut State, place: Place, node: &Node, trigger: &Trigger) -> Option<Next> {
    if node.parent.is_none() {
        state.book.at_end(node.process, state.now);
        if let Some(seen) = state.seen.get_mut(node.process.at()) {
            seen.at_ends += 1;
        }
    }
    match trigger {
        Trigger::Error => return terminate::fails(plan, state, place),
        Trigger::Terminate => {
            let scope = state.live.token(place)?.scope;
            terminate::ends_all(plan, state, scope, Some(place));
        }
        _ => {}
    }
    dies(state, place)
}

/// The token at `place` ends. When it was the last of its instance, that is complete: a sub-process gives back the token that waits outside.
fn dies(state: &mut State, place: Place) -> Option<Next> {
    let scope = state.ends(place)?;
    is_complete(state, &scope);
    scope.outer.map(|outer| (outer, None))
}
