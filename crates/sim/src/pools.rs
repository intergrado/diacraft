//! The resources of a run: who holds them and who waits for them.

mod count;
mod queue;
mod request;

use std::collections::BTreeSet;
use std::ops::Range;

use crate::ids::{NodeId, Position as _, ResourceId};
use crate::limits::MAX_NEEDS_EACH;
use crate::results::ResourceResult;
use crate::scenario::{How, Need, Needs, Resource, Scenario};
use crate::tally;
use crate::time::Ticks;
use count::Count;
use queue::{Place, Queue};
use request::{Request, Requests};

/// The resources, first come, first served at each of them.
///
/// A request stands in the queue of every resource it names and takes from one only when nobody stands before it there. While it waits it holds
/// nothing, so two requests never block each other. Between two calls nobody waits who could start.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Pools {
    pools: Vec<Pool>,
    /// What each element needs, as [`to_be_met`] says it. None starts at once.
    needs: Vec<Option<Needs>>,
    requests: Requests,
    /// How many requests there were.
    asked: u64,
    closed: bool,
}

/// A token that asks for resources: its place in the run's list of tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Ticket(pub u32);

/// One resource.
#[derive(Clone, Debug, PartialEq)]
struct Pool {
    queue: Queue,
    count: Count,
}

impl Pools {
    /// The resources of `scenario`, all of them free. A run asks for them from the level of resources on.
    pub(crate) fn new(scenario: &Scenario) -> Self {
        let from = scenario.warm_up.map_or(Ticks::ZERO, |span| Ticks::of(span.value, span.unit));
        let pool = |resource| Pool { queue: Queue::default(), count: Count::new(resource, scenario.unit, from) };
        let needs = |needs: &Needs| Some(to_be_met(needs, &scenario.resources)).filter(|needs| !needs.of.is_empty());
        Self {
            pools: scenario.resources.iter().map(pool).collect(),
            needs: scenario.nodes.iter().map(|data| data.needs.as_ref().and_then(needs)).collect(),
            requests: Requests::default(),
            asked: 0,
            closed: false,
        }
    }

    /// The token `ticket` comes to the activity `node` and asks for what that needs: true when its work starts at once. Else it waits until a later
    /// call names it. A ticket has one request at a time: one that asks again before it is done gets the same answer.
    pub(crate) fn ask(&mut self, ticket: Ticket, node: NodeId, now: Ticks) -> bool {
        if self.closed {
            return false;
        }
        let Some(needs) = self.needs.get(node.at()).and_then(Option::as_ref) else { return true };
        if let Some(open) = self.requests.of(ticket) {
            return !open.holds.is_empty();
        }
        let place = Place { number: self.asked, ticket };
        self.asked += 1;
        let free = free_for(&self.pools, needs, place.number);
        if let Some(holds) = &free {
            take(&mut self.pools, needs, holds, now);
        } else {
            for need in &needs.of {
                if let Some(pool) = self.pools.get_mut(need.resource.at()) {
                    pool.queue.join(place);
                }
            }
        }
        let starts = free.is_some();
        self.requests.open(ticket, Request { number: place.number, node, holds: free.unwrap_or_default() });
        starts
    }

    /// The work of `ticket` ends and what it held is free. Who starts now is added to `starts`, in order.
    pub(crate) fn give_back(&mut self, ticket: Ticket, now: Ticks, starts: &mut Vec<Ticket>) {
        self.leave(ticket, now, starts);
    }

    /// The token `ticket` waits or works no more, whether its work is done or not: it leaves its queues, or what it held is free. Who starts now is
    /// added to `starts`, in order.
    pub(crate) fn leave(&mut self, ticket: Ticket, now: Ticks, starts: &mut Vec<Ticket>) {
        let Some(request) = self.requests.close(ticket) else { return };
        let Some(needs) = self.needs.get(request.node.at()).and_then(Option::as_ref) else { return };
        let mut heads = BTreeSet::new();
        if request.holds.is_empty() {
            leave_queues(&mut self.pools, needs, &self.requests, &mut heads);
        } else {
            for need in needs.of.get(request.holds).unwrap_or_default() {
                if let Some(pool) = self.pools.get_mut(need.resource.at()) {
                    pool.count.give(need.quantity, now);
                    heads.extend(pool.queue.first());
                }
            }
        }
        if !self.closed {
            self.start(heads, now, starts);
        }
    }

    /// How many asked before `ticket`, while that waits for resources or holds some.
    pub(crate) fn asked_before(&self, ticket: Ticket) -> Option<u64> {
        self.requests.of(ticket).map(|request| request.number)
    }

    /// The run is at its end: from here on nobody starts, and nothing is charged for work that does not begin.
    pub(crate) fn close(&mut self) {
        self.closed = true;
    }

    /// How many units of `resource` are held at this moment.
    pub(crate) fn in_use(&self, resource: ResourceId) -> u32 {
        self.pools.get(resource.at()).map_or(0, |pool| pool.count.in_use())
    }

    /// What there is to say of each resource when the run has come to `at`.
    pub(crate) fn results(&self, at: Ticks) -> Vec<ResourceResult> {
        self.pools.iter().map(|pool| pool.count.result(at)).collect()
    }

    /// Starts the work of all who can start now, who asked first before the others. `heads` are the first of each queue at which units came back or
    /// somebody left. Nobody else can start: for the others nothing has changed.
    fn start(&mut self, mut heads: BTreeSet<Place>, now: Ticks, starts: &mut Vec<Ticket>) {
        while let Some(place) = heads.pop_first() {
            let Some(request) = self.requests.of_mut(place.ticket) else { continue };
            let Some(needs) = self.needs.get(request.node.at()).and_then(Option::as_ref) else { continue };
            // Who cannot start now can only do so after one more change at a queue of theirs, and that names them again.
            let Some(holds) = free_for(&self.pools, needs, place.number) else { continue };
            take(&mut self.pools, needs, &holds, now);
            request.holds = holds;
            leave_queues(&mut self.pools, needs, &self.requests, &mut heads);
            starts.push(place.ticket);
        }
    }
}

/// What has to be free for `needs`, each resource named once. A quantity of 0 is no need. All of one resource are added up, and of one that is an
/// alternative to itself the first counts. An alternative of more units than there are is left out when another one can be met.
fn to_be_met(needs: &Needs, resources: &[Resource]) -> Needs {
    let mut of: Vec<Need> = Vec::new();
    // With a longer list there is no run.
    for need in needs.of.iter().filter(|need| need.quantity > 0).take(MAX_NEEDS_EACH) {
        tally::step();
        match of.iter_mut().find(|other| other.resource == need.resource) {
            Some(same) if needs.how == How::All => same.quantity = same.quantity.saturating_add(need.quantity),
            Some(_) => {}
            None => of.push(*need),
        }
    }
    let enough = |need: &Need| resources.get(need.resource.at()).is_some_and(|resource| need.quantity <= resource.quantity);
    if needs.how == How::Any && of.iter().any(enough) {
        of.retain(enough);
    }
    Needs { how: needs.how, of }
}

/// Which of `needs` the request `number` can take now: all, or the first alternative, of what has enough free and nobody before it in the queue.
fn free_for(pools: &[Pool], needs: &Needs, number: u64) -> Option<Range<usize>> {
    let free = |need: &Need| {
        tally::step();
        pools
            .get(need.resource.at())
            .is_some_and(|pool| pool.queue.first().is_none_or(|first| first.number >= number) && pool.count.free() >= need.quantity)
    };
    match needs.how {
        How::All => needs.of.iter().all(free).then_some(0..needs.of.len()),
        How::Any => needs.of.iter().position(free).map(|at| at..at + 1),
    }
}

/// Takes the units of those of `needs` that are at `holds`.
fn take(pools: &mut [Pool], needs: &Needs, holds: &Range<usize>, now: Ticks) {
    for need in needs.of.get(holds.clone()).unwrap_or_default() {
        if let Some(pool) = pools.get_mut(need.resource.at()) {
            pool.count.take(need.quantity, now);
        }
    }
}

/// A request with `needs` waits no more, as `requests` already say: it leaves its queues, and `heads` gets who is the first there now.
fn leave_queues(pools: &mut [Pool], needs: &Needs, requests: &Requests, heads: &mut BTreeSet<Place>) {
    for need in &needs.of {
        if let Some(pool) = pools.get_mut(need.resource.at()) {
            pool.queue.one_left(requests);
            heads.extend(pool.queue.first());
        }
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/sim/src/pools/tests.rs"]
mod tests;
