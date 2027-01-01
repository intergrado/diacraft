//! The tokens that arrive at the entries of the processes.

use std::collections::BTreeMap;

use super::enter;
use super::plan::Plan;
use super::queue::{Event, Queue};
use super::state::State;
use crate::ids::{NodeId, Position as _};
use crate::random::Use;
use crate::time::Ticks;

/// What is still to arrive. Each entry has one arrival at a time in the queue, and that makes the next, so a million of them never stand there
/// together.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Arrivals {
    /// How many more come at each entry, the one in the queue among them, or none for an entry that never stops.
    left: BTreeMap<NodeId, Option<u32>>,
    /// The arrivals of all entries, when each has a number of them.
    all: Option<u64>,
}

impl Arrivals {
    /// The arrivals of `plan`, the first of each entry in `queue`.
    pub(super) fn new(plan: &Plan, queue: &mut Queue) -> Self {
        let mut left = BTreeMap::new();
        for id in plan.graph.entries(None) {
            let number = plan.data(*id).and_then(|data| data.arrivals);
            if number.map_or(plan.interval(*id).is_some(), |number| number > 0) {
                left.insert(*id, number);
                queue.put(Ticks::ZERO, Event::Arrival(*id));
            }
        }
        let all = left.values().try_fold(0_u64, |all, number| all.checked_add(u64::from((*number)?)));
        Self { left, all }
    }

    /// The number of all arrivals, those to come among them, when every entry has one.
    pub(super) fn all(&self) -> Option<u64> {
        self.all
    }

    /// Counts one arrival at `node`, and says whether another one follows.
    fn is_followed(&mut self, node: NodeId) -> bool {
        match self.left.get_mut(&node) {
            Some(Some(left)) => {
                *left = left.saturating_sub(1);
                *left > 0
            }
            Some(None) => true,
            None => false,
        }
    }
}

/// A token arrives at the entry `node`: a new case begins with an instance of its process, and the token leaves the entry at once or begins its work
/// there. Then the next arrival is made.
pub(super) fn arrives(plan: &Plan, state: &mut State, node: NodeId) {
    let Some(case) = state.may_make().then(|| state.cases.begin()) else { return };
    begins(plan, state, node, case);
    if state.arrivals.is_followed(node) {
        let interval = plan.interval(node).map_or(Ticks::ZERO, |timing| state.draws.time(node, Use::Interval, timing));
        state.queue.put(state.now.later(interval), Event::Arrival(node));
    }
}

/// A message or a signal comes to the start event `node` at the top: an instance of its process begins in the case of the sender.
pub(super) fn is_sent_for(plan: &Plan, state: &mut State, node: NodeId, case: u32) {
    if state.may_make() {
        begins(plan, state, node, case);
    }
}

/// An instance of the process of `node` begins in `case`, with one token there. The caller has seen that it may be made.
fn begins(plan: &Plan, state: &mut State, node: NodeId, case: u32) {
    let Some(process) = plan.node(node).map(|node| node.process) else { return };
    let Some(token) = state.live.begin(process, case, state.now, None).and_then(|scope| state.make(scope, node)) else { return };
    state.cases.hold(case);
    state.book.created(process, state.now);
    if let Some(seen) = state.seen.get_mut(process.at()) {
        seen.begun += 1;
    }
    enter::comes(plan, state, token);
}
