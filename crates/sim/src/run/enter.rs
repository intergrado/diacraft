//! What a token does at each element.

use std::mem;
use std::num::NonZeroU32;

use super::plan::Plan;
use super::slots::Place;
use super::state::State;
use super::token::Doing;
use super::{boundary, joins, leave, race};
use crate::ids::NodeId;
use crate::level::Level;
use crate::model::{Gateway, Kind};
use crate::pools::{Pools, Ticket};
use crate::random::Use;
use crate::time::Ticks;

/// How a token gives up its resources: [`Pools::give_back`] when its work is done, [`Pools::leave`] when it is not.
type GiveUp = fn(&mut Pools, Ticket, Ticks, &mut Vec<Ticket>);

/// The token at `place` comes to its element.
pub(super) fn comes(plan: &Plan, state: &mut State, place: Place) {
    let Some((node, flow)) = state.comes(place) else { return };
    match (plan.node(node).map(|node| &node.kind), flow) {
        (Some(Kind::Catch(_)), _) => catches(plan, state, place, node),
        (Some(Kind::SubProcess(_)), _) if plan.has_content(node) => goes_inside(plan, state, place, node),
        (Some(Kind::Activity(_) | Kind::SubProcess(_)), _) => works(plan, state, place, node, false),
        (Some(Kind::Gateway(Gateway::Event)), _) if plan.races.are_after(node) => race::begins(plan, state, place, node),
        (Some(Kind::Gateway(Gateway::Parallel | Gateway::Inclusive)), Some(flow)) if plan.has_several_incoming(node) => {
            joins::comes(plan, state, place, flow);
        }
        _ => passes(plan, state, place, node),
    }
}

/// The token at `place` comes to the event or the receive task that won the race after an event gateway. An event is over with that, and a receive
/// task has its message.
pub(super) fn has_won(plan: &Plan, state: &mut State, place: Place) {
    let Some((node, _)) = state.comes(place) else { return };
    if plan.node(node).is_some_and(|node| node.kind.is_work()) {
        works(plan, state, place, node, true);
    } else {
        passes(plan, state, place, node);
    }
}

/// The work or the wait of the token at `place` ends. What it held goes back first, and whoever can start now starts; then it goes on.
pub(super) fn ends(plan: &Plan, state: &mut State, place: Place) {
    if state.live.token(place).is_some_and(|token| token.doing == Doing::Works) {
        gives_up(plan, state, place, Pools::give_back);
    }
    leave::leaves(plan, state, place);
}

/// The token at `place` holds no resources any more and waits for none, and whoever can start now starts.
pub(super) fn gives_up(plan: &Plan, state: &mut State, place: Place, how: GiveUp) {
    if plan.level < Level::Resources {
        return;
    }
    let mut starts = mem::take(&mut state.starts);
    how(&mut state.pools, ticket(place), state.now, &mut starts);
    for next in starts.drain(..) {
        if let Some(next) = NonZeroU32::new(next.0) {
            begins(state, Place(next));
        }
    }
    state.starts = starts;
}

/// Nothing holds the token here: it goes on in the same event.
pub(super) fn passes(plan: &Plan, state: &mut State, place: Place, node: NodeId) {
    state.book.started(node, state.now, Ticks::ZERO);
    leave::leaves(plan, state, place);
}

/// An activity asks for what it needs, and its work takes `takes`.
pub(super) fn asks(plan: &Plan, state: &mut State, place: Place, node: NodeId, takes: Ticks) {
    state.does(place, Doing::Asks { takes });
    // The wait for a message before this is no wait for a resource.
    if state.live.token(place).is_some_and(|token| token.came < state.now)
        && let Some(stay) = state.live.stay_mut(place)
    {
        stay.asks(state.now);
    }
    let may_begin = !state.end.is_closed() && (plan.level < Level::Resources || state.pools.ask(ticket(place), node, state.now));
    if may_begin {
        begins(state, place);
    }
}

/// What the resources know a token by.
pub(super) fn ticket(place: Place) -> Ticket {
    Ticket(place.0.get())
}

/// A catching event. One with a sender keeps the token until a message or a signal comes, whatever its time. Any other keeps it for its time.
fn catches(plan: &Plan, state: &mut State, place: Place, node: NodeId) {
    if plan.graph.has_sender(node) {
        if takes_kept(state, place, node) {
            passes(plan, state, place, node);
        } else {
            state.waits(place, Doing::Waits);
        }
        return;
    }
    let takes = drawn(plan, state, node);
    if takes == Ticks::ZERO {
        passes(plan, state, place, node);
        return;
    }
    state.book.started(node, state.now, Ticks::ZERO);
    state.does(place, Doing::Stays);
    state.end_after(place, takes);
}

/// A token is in an activity. Its time is drawn here and not when the work begins, so that a longer queue changes no token's time. A receive task
/// waits for its message, unless the token `has_message`.
fn works(plan: &Plan, state: &mut State, place: Place, node: NodeId, has_message: bool) {
    boundary::stands_ready(plan, state, place, node);
    let takes = drawn(plan, state, node);
    if !has_message && plan.receives(node) && !takes_kept(state, place, node) {
        state.waits(place, Doing::Receives { takes });
        return;
    }
    asks(plan, state, place, node, takes);
}

/// The work of the token at `place` begins.
fn begins(state: &mut State, place: Place) {
    let asked = state.live.stay(place).and_then(|stay| stay.asked());
    let Some(token) = state.live.token_mut(place) else { return };
    let Doing::Asks { takes } = token.doing else { return };
    token.doing = Doing::Works;
    let (node, asked) = (token.node, asked.unwrap_or(token.came));
    state.book.started(node, state.now, state.since(asked));
    state.end_after(place, takes);
}

/// A sub-process begins an instance of its content, with a token at each of its entries, and the token waits for its end. Where nothing
/// inside can begin, the token goes on at once.
fn goes_inside(plan: &Plan, state: &mut State, place: Place, node: NodeId) {
    let entries = plan.graph.entries(Some(node));
    let around = state.live.token(place).and_then(|token| state.live.scope(token.scope)).map(|scope| (scope.process, scope.case));
    let (Some((process, case)), false) = (around, entries.is_empty()) else {
        passes(plan, state, place, node);
        return;
    };
    state.book.started(node, state.now, Ticks::ZERO);
    boundary::stands_ready(plan, state, place, node);
    let Some(inside) = state.live.begin(process, case, state.now, Some(place)) else { return };
    state.does(place, Doing::Inside(inside));
    for entry in entries {
        if !state.may_make() {
            return;
        }
        if let Some(token) = state.make(inside, *entry) {
            state.send(token, *entry);
        }
    }
}

/// Whether a message or a signal was kept for the token at `place`, which takes it.
fn takes_kept(state: &mut State, place: Place, node: NodeId) -> bool {
    state.live.case_of(place).is_some_and(|case| state.cases.take(case, node))
}

/// The time of `node` for one token: none where the level reads no times or nobody gave one.
pub(super) fn drawn(plan: &Plan, state: &mut State, node: NodeId) -> Ticks {
    plan.time(node).map_or(Ticks::ZERO, |timing| state.draws.time(node, Use::Time, timing))
}
