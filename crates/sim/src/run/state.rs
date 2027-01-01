//! Everything of a run that changes while it goes on.

use std::num::NonZeroU32;

use super::arrivals::Arrivals;
use super::cases::Cases;
use super::end::End;
use super::inclusive::{Inclusive, Spot};
use super::instances::Instances;
use super::joins::Joins;
use super::moves::Moves;
use super::notes::Seen;
use super::plan::Plan;
use super::queue::{Event, Queue};
use super::scope::Scope;
use super::slots::Place;
use super::token::Doing;
use super::{Ended, Limit};
use crate::book::Book;
use crate::ids::{FlowId, NodeId, Position as _};
use crate::limits::MAX_TOKENS;
use crate::pools::{Pools, Ticket};
use crate::random::Draws;
use crate::time::Ticks;

/// Where a run stands.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct State {
    pub(super) now: Ticks,
    /// The events worked through.
    pub(super) events: u64,
    /// The tokens made.
    pub(super) made: u64,
    pub(super) end: End,
    pub(super) queue: Queue,
    pub(super) live: Instances,
    pub(super) joins: Joins,
    pub(super) inclusive: Inclusive,
    pub(super) arrivals: Arrivals,
    pub(super) cases: Cases,
    pub(super) draws: Draws,
    pub(super) book: Book,
    pub(super) pools: Pools,
    pub(super) moves: Moves,
    /// What the notes tell of each process.
    pub(super) seen: Vec<Seen>,
    /// How many tokens of each element were taken away while they waited there.
    pub(super) taken_away: Vec<u64>,
    /// The flows that a token takes, a list that is used again for each token.
    pub(super) taken: Vec<FlowId>,
    /// Those whose work starts when units go back, used again likewise.
    pub(super) starts: Vec<Ticket>,
}

impl State {
    /// The state before the first event, with the first arrival of each entry to come.
    pub(super) fn new(plan: &Plan) -> Self {
        let mut queue = Queue::default();
        let arrivals = Arrivals::new(plan, &mut queue);
        Self {
            now: Ticks::ZERO,
            events: 0,
            made: 0,
            end: End::new(plan.duration()),
            queue,
            live: Instances::default(),
            joins: Joins::default(),
            inclusive: Inclusive::new(plan),
            arrivals,
            cases: Cases::default(),
            draws: Draws::new(plan.scenario.seed, plan.model.nodes.len()),
            book: Book::new(&plan.model, &plan.scenario, plan.level),
            pools: Pools::new(&plan.scenario),
            moves: Moves::default(),
            seen: vec![Seen::default(); plan.model.processes.len()],
            taken_away: vec![0; plan.model.nodes.len()],
            taken: Vec::new(),
            starts: Vec::new(),
        }
    }

    /// Whether one more token may be made, which then counts. At the limit the run ends instead.
    pub(super) fn may_make(&mut self) -> bool {
        if self.made >= MAX_TOKENS {
            self.end.set(Ended::Limit(Limit::Tokens));
            return false;
        }
        self.made += 1;
        true
    }

    /// Makes a token in the instance `scope`, on its way to `node`.
    pub(super) fn make(&mut self, scope: Place, node: NodeId) -> Option<Place> {
        let token = self.live.make(scope, node)?;
        self.inclusive.moved(None, self.spot(token));
        Some(token)
    }

    /// The token at `place` comes to its element: which one that is, and the flow that it came by.
    pub(super) fn comes(&mut self, place: Place) -> Option<(NodeId, Option<FlowId>)> {
        let token = self.live.token_mut(place)?;
        token.came = self.now;
        // Far fewer events than this counts are worked through.
        token.number = u32::try_from(self.events).unwrap_or(u32::MAX);
        let node = token.node;
        let flow = if let Doing::Comes(flow) = token.doing { flow } else { None };
        self.book.entered(node, self.now);
        Some((node, flow))
    }

    /// The token at `place` begins to do `doing` at its element.
    pub(super) fn does(&mut self, place: Place, doing: Doing) {
        self.moves_by(place, |live| {
            if let Some(token) = live.token_mut(place) {
                token.doing = doing;
            }
        });
    }

    /// Ends the token at `place`. When it was the last of its instance, that comes back.
    pub(super) fn ends(&mut self, place: Place) -> Option<Scope> {
        self.moves_by(place, |live| live.end(place))
    }

    /// Sends the token at `place` along `flow`. Its coming is an event of its own.
    pub(super) fn send_along(&mut self, plan: &Plan, place: Place, flow: FlowId) {
        self.goes_along(plan, place, flow);
        self.is_to_come(place);
    }

    /// Sends the token at `place` to `node`, without a flow. Its coming is an event of its own.
    pub(super) fn send(&mut self, place: Place, node: NodeId) {
        self.puts(place, node, None);
        self.is_to_come(place);
    }

    /// The token at `place` goes along `flow` in this event, and stands before the element there.
    pub(super) fn goes_along(&mut self, plan: &Plan, place: Place, flow: FlowId) {
        let Some(to) = plan.to(flow) else { return };
        self.book.went(flow, self.now);
        self.moves.add(self.now, flow);
        self.puts(place, to, Some(flow));
    }

    /// Puts the token at `place` before `node` in this event: what was made for the visit that it was on is over.
    pub(super) fn puts(&mut self, place: Place, node: NodeId, flow: Option<FlowId>) {
        self.moves_by(place, |live| live.send(place, node, flow));
    }

    /// The work or the wait of the token at `place` ends after `takes`.
    pub(super) fn end_after(&mut self, place: Place, takes: Ticks) {
        if let Some(visit) = self.live.visit(place) {
            self.queue.put(self.now.later(takes), Event::Ends(visit));
        }
    }

    /// The next deadline of the token at `place` is at `at` and has this number.
    pub(super) fn puts_deadline(&mut self, place: Place, (at, number): (Ticks, u64)) {
        let Some(visit) = self.live.visit(place) else { return };
        self.queue.put_due(at, number, visit);
        let live = &self.live;
        // Most deadlines are over before their time, and a loop would leave millions of them.
        self.queue.tidy(|event| match event {
            Event::Comes(visit) | Event::Ends(visit) | Event::Due(visit) => live.is_on(*visit),
            Event::Arrival(_) | Event::Sends { .. } => true,
        });
    }

    /// The token at `place` waits for a message or a signal from here on: `doing` says how.
    pub(super) fn waits(&mut self, place: Place, doing: Doing) {
        self.does(place, doing);
        if let (Some(case), Some(token)) = (self.live.case_of(place), self.live.token(place)) {
            self.cases.waiting.add((case, token.node, token.number, place));
        }
    }

    /// The token at `place` waits for no message any more, if it did: how it waited.
    pub(super) fn stops_waiting(&mut self, place: Place) -> Option<Doing> {
        let token = self.live.token(place)?;
        if !matches!(token.doing, Doing::Waits | Doing::Receives { .. } | Doing::Races(_)) {
            return None;
        }
        self.cases.waiting.remove((self.live.case_of(place)?, token.node, token.number, place));
        Some(token.doing)
    }

    /// Counts the token at `place`, which ends or is interrupted, when it waits at its element: it does so no more, though it has begun nothing.
    pub(super) fn takes_away(&mut self, place: Place) {
        if let Some(token) = self.live.token(place).filter(|token| token.is_waiting())
            && let Some(count) = self.taken_away.get_mut(token.node.at())
        {
            *count += 1;
        }
    }

    /// How long ago `then` is.
    pub(super) fn since(&self, then: Ticks) -> Ticks {
        Ticks(self.now.0.saturating_sub(then.0))
    }

    /// The token at `place` comes to the element that it was sent to.
    fn is_to_come(&mut self, place: Place) {
        if let Some(visit) = self.live.visit(place) {
            self.queue.put(self.now, Event::Comes(visit));
        }
    }

    /// Does `change`, which may move or end the token at `place`, and tells the inclusive joins where that was and is.
    fn moves_by<T>(&mut self, place: Place, change: impl FnOnce(&mut Instances) -> T) -> T {
        let from = self.spot(place);
        let result = change(&mut self.live);
        let to = self.spot(place);
        if from != to {
            self.inclusive.moved(from, to);
        }
        result
    }

    /// Where the token at `place` is, with the number of its instance. `None` where no inclusive join stands, and for a token that has ended.
    fn spot(&self, place: Place) -> Option<(NonZeroU32, Spot)> {
        let token = self.live.token(place).filter(|token| self.inclusive.watches(token.node))?;
        Some((self.live.scope(token.scope)?.number, token.spot()))
    }
}
