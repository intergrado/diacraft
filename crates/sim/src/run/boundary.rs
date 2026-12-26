//! The events on the edge of an activity: when each happens, and what it does.

mod stay;

pub(super) use stay::Stay;

use std::collections::BTreeMap;

use super::plan::Plan;
use super::slots::{Place, Turn};
use super::state::State;
use super::{enter, leave, terminate};
use crate::ids::NodeId;
use crate::model::{Kind, Trigger};
use crate::random::Use;
use crate::time::Ticks;
use stay::Due;

/// The events on every edge that has some, sorted once by what makes them happen at the level of the run.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Edges(BTreeMap<NodeId, Edge>);

/// The events on one edge. Each list is in the model's order. An event that nothing makes happen is in none of them.
#[derive(Clone, Debug, Default, PartialEq)]
struct Edge {
    /// Whether a message or a signal makes one of them happen.
    hears: bool,
    /// The one that takes the errors of the sub-process.
    error: Option<NodeId>,
    /// Those that happen when their time is over, each with whether it interrupts.
    timed: Vec<(NodeId, bool)>,
    /// Those that a chance at the end of the work makes happen and that interrupt, each with the sum of the probabilities up to its own.
    interrupting: Vec<(NodeId, f64)>,
    /// Those that a chance makes happen and that do not interrupt, each with its probability.
    beside: Vec<(NodeId, f64)>,
}

impl Edges {
    pub(super) fn new(plan: &Plan) -> Self {
        let hosts = plan.model.each_node().map(|(id, _)| (id, plan.graph.boundaries(id))).filter(|(_, events)| !events.is_empty());
        Self(hosts.map(|(id, events)| (id, edge(plan, events))).collect())
    }

    /// The event on the edge of `node` that takes an error from inside: the first error event there.
    pub(super) fn error_on(&self, node: NodeId) -> Option<NodeId> {
        self.0.get(&node)?.error
    }
}

/// The edge with `events`. The first way that fits an event is the one it happens by: its sender, its time, its probability.
fn edge(plan: &Plan, events: &[NodeId]) -> Edge {
    let (mut edge, mut sum) = (Edge::default(), 0.0);
    for id in events {
        let Some(Kind::Boundary { trigger, interrupts, .. }) = plan.node(*id).map(|node| &node.kind) else { continue };
        if *trigger == Trigger::Error {
            edge.error = edge.error.or(Some(*id));
        }
        let share = plan.data(*id).and_then(|data| data.probability);
        if plan.graph.has_sender(*id) {
            edge.hears = true;
        } else if plan.graph.takes_error(*id) {
            // The error is its sender, whichever of the error events there takes it.
        } else if plan.time(*id).is_some() {
            edge.timed.push((*id, *interrupts));
        } else if let Some(share) = share {
            if *interrupts {
                sum += share;
                edge.interrupting.push((*id, sum));
            } else {
                edge.beside.push((*id, share));
            }
        }
    }
    edge
}

/// The token at `place` has come to the activity `node`, and the events on the edge stand ready for it until its work ends. Their times are drawn
/// now.
///
/// Only the next deadline stands in the queue. The token keeps the others, but for those behind the first one that interrupts, which can never come.
/// Each that it keeps counts as an event towards the limit of the run, for a model may have thousands of them on one edge.
pub(super) fn stands_ready(plan: &Plan, state: &mut State, place: Place, node: NodeId) {
    let Some(edge) = plan.edges.0.get(&node) else { return };
    if edge.hears
        && let (Some(case), Some(token)) = (state.live.case_of(place), state.live.token(place))
    {
        state.cases.inside.add((case, node, token.number, place));
    }
    if edge.timed.is_empty() {
        return;
    }
    let mut dues = Vec::with_capacity(edge.timed.len());
    for (event, (id, _)) in (0..).zip(&edge.timed) {
        dues.push(Due { at: state.now.later(enter::drawn(plan, state, *id)), event });
    }
    dues.sort_unstable();
    let interrupts = |due: &Due| edge.timed.get(due.event as usize).is_some_and(|(_, interrupts)| *interrupts);
    if let Some(last) = dues.iter().position(interrupts) {
        dues.truncate(last + 1);
    }
    state.events += dues.len() as u64 - 1;
    let first = state.queue.numbers(edge.timed.len());
    let Some(stay) = state.live.stay_mut(place) else { return };
    stay.set(dues, first);
    if let Some(next) = stay.next() {
        state.puts_deadline(place, next);
    }
}

/// The next deadline of the token at `place` has come, and its event happens. The one after it is made ready before.
pub(super) fn is_due(plan: &Plan, state: &mut State, place: Place) {
    let Some(edge) = state.live.token(place).and_then(|token| plan.edges.0.get(&token.node)) else { return };
    let Some(stay) = state.live.stay_mut(place) else { return };
    let (event, next) = (stay.take(), stay.next());
    if let Some(next) = next {
        state.puts_deadline(place, next);
    }
    if let Some((event, interrupts)) = event.and_then(|event| edge.timed.get(event as usize)) {
        happens(plan, state, place, *event, *interrupts);
    }
}

/// A message or a signal comes to `event` on the edge of `node`: a message for the token that came to the activity first, a signal for every token in
/// it. With no token of the case there it is lost.
pub(super) fn hears(plan: &Plan, state: &mut State, node: NodeId, event: NodeId, case: u32, is_signal: bool) {
    let Some(Kind::Boundary { interrupts, .. }) = plan.node(event).map(|node| &node.kind) else { return };
    let most = if is_signal { usize::MAX } else { 1 };
    let visits: Vec<Turn> = state.cases.inside.at(case, node).take(most).filter_map(|(_, place)| state.live.visit(place)).collect();
    for visit in visits {
        if state.end.how().is_some() {
            return;
        }
        if state.live.is_on(visit) {
            happens(plan, state, visit.place, event, *interrupts);
        }
    }
}

/// The work of the token at `place` has ended: the event on the edge that a chance makes interrupt it all the same. Those that interrupt share one
/// draw. When none of them happens, each that does not interrupt has a draw of its own, and a new token starts at each that happens.
pub(super) fn by_chance(plan: &Plan, state: &mut State, place: Place) -> Option<NodeId> {
    let node = state.live.token(place)?.node;
    let edge = plan.edges.0.get(&node)?;
    if !edge.interrupting.is_empty() {
        let drawn = state.draws.share(node, Use::Choice);
        let at = edge.interrupting.partition_point(|(_, sum)| *sum <= drawn);
        if let Some((event, _)) = edge.interrupting.get(at) {
            return Some(*event);
        }
    }
    for (event, share) in &edge.beside {
        if state.draws.share(*event, Use::Choice) < *share {
            starts_at(plan, state, place, *event);
        }
    }
    None
}

/// What the token at `place` did at its activity is over, and no event on the edge stands ready for it any more.
pub(super) fn is_over(plan: &Plan, state: &mut State, place: Place) {
    let Some(token) = state.live.token(place) else { return };
    let (node, number) = (token.node, token.number);
    if plan.edges.0.get(&node).is_some_and(|edge| edge.hears)
        && let Some(case) = state.live.case_of(place)
    {
        state.cases.inside.remove((case, node, number, place));
    }
    state.live.drop_stay(place);
}

/// The token at `place` goes out by `event`, which has interrupted its activity. The event is over at once.
pub(super) fn goes_out_by(state: &mut State, place: Place, event: NodeId) {
    state.puts(place, event, None);
    state.comes(place);
    state.book.started(event, state.now, Ticks::ZERO);
    leave::is_done(state, place);
}

/// `event` happens for the token at `place`.
fn happens(plan: &Plan, state: &mut State, place: Place, event: NodeId, interrupts: bool) {
    if interrupts {
        terminate::lets_go(plan, state, place);
        leave::leaves_by(plan, state, place, event);
    } else {
        starts_at(plan, state, place, event);
    }
}

/// A new token starts at `event`, beside the one at `place`, which goes on with its work.
fn starts_at(plan: &Plan, state: &mut State, place: Place, event: NodeId) {
    let Some(scope) = state.live.token(place).map(|token| token.scope) else { return };
    if !state.may_make() {
        return;
    }
    if let Some(token) = state.make(scope, event) {
        state.comes(token);
        enter::passes(plan, state, token, event);
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sim/src/run/boundary/tests.rs"]
mod tests;
