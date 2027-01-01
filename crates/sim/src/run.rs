//! A run: the events of a process, worked through one after the other.

mod arrivals;
mod boundary;
mod cases;
mod counts;
mod end;
mod ended;
mod enter;
mod inclusive;
mod instances;
mod joins;
mod leave;
mod messages;
mod moves;
mod notes;
mod plan;
mod progress;
mod queue;
mod race;
mod scope;
mod slots;
mod state;
mod terminate;
mod token;
mod ways;

pub use counts::Counts;
pub use ended::{Ended, Limit};
pub use moves::Move;
pub use progress::Progress;

use crate::check::{Finding, Refusal, Weight, checked};
use crate::ids::{NodeId, Position as _, ResourceId};
use crate::level::Level;
use crate::model::Model;
use crate::results::Results;
use crate::scenario::Scenario;
use crate::time::{Ticks, exact};
use plan::Plan;
use queue::Event;
use state::State;
use token::Doing;

/// A run of a model. The caller steps it, so that a window stays alive while it goes on.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    plan: Plan,
    state: State,
}

/// Why there is no run.
#[derive(Clone, Debug, PartialEq)]
pub enum NotRun {
    /// The model is over a limit or broken.
    Refused(Refusal),
    /// All that the check found, at least one finding that stops the run among it.
    Stopped(Vec<Finding>),
}

impl Run {
    /// Checks `model` and `scenario`, and makes a run of them that has not taken a step.
    ///
    /// # Errors
    /// The check refuses the model or finds something that stops a run.
    pub fn new(model: Model, scenario: Scenario, level: Level) -> Result<Self, NotRun> {
        let (graph, findings) = checked(&model, &scenario, level).map_err(NotRun::Refused)?;
        if findings.iter().any(|finding| finding.weight == Weight::Stops) {
            return Err(NotRun::Stopped(findings));
        }
        let plan = Plan::new(model, scenario, graph, level);
        let state = State::new(&plan);
        Ok(Self { plan, state })
    }

    /// Works through at most `events` events and returns. How the events are shared out among calls changes no result.
    ///
    /// The tokens that an inclusive join looks at count as events, and so do the deadlines that a token keeps, so the last event may bring the number
    /// above `events`.
    pub fn step(&mut self, events: u32) -> Progress {
        self.state.moves.clear();
        let mut left = events;
        // The end is looked for behind the last event too, so a run that has nothing left says so in the step that did its last event.
        while let Some((at, event)) = end::next(&mut self.state) {
            if left == 0 {
                break;
            }
            let before = self.state.events;
            self.state.queue.take();
            happens(&self.plan, &mut self.state, at, event);
            left = left.saturating_sub(u32::try_from(self.state.events - before).unwrap_or(u32::MAX));
        }
        self.state.moves.rest();
        self.progress()
    }

    /// Ends the run at its present time. Its results stand.
    pub fn stop(&mut self) {
        self.state.end.set(Ended::Stopped);
    }

    /// How far the run has come.
    #[must_use]
    pub fn progress(&self) -> Progress {
        let state = &self.state;
        let (created, completed) = state.book.created_and_completed();
        Progress { at: state.now, events: state.events, created, completed, share: self.share(), ended: state.end.how() }
    }

    /// The counts of `node` at this moment.
    #[must_use]
    pub fn counts(&self, node: NodeId) -> Counts {
        let (counts, gone) = (self.state.book.counts(node), self.state.taken_away.get(node.at()).copied().unwrap_or(0));
        Counts { waiting: counts.waiting.saturating_sub(gone), ..counts }
    }

    /// How many tokens are at each element now, in the model's order. A token on its way along a flow is at none, and an interrupted or ended one is
    /// no longer there.
    #[must_use]
    pub fn inside(&self) -> Vec<u64> {
        let mut inside = vec![0; self.plan.model.nodes.len()];
        for token in self.state.live.tokens().filter(|token| !matches!(token.doing, Doing::Comes(_))) {
            if let Some(count) = inside.get_mut(token.node.at()) {
                *count += 1;
            }
        }
        inside
    }

    /// How many units of `resource` are in use at this moment.
    #[must_use]
    pub fn in_use(&self, resource: ResourceId) -> u32 {
        self.state.pools.in_use(resource)
    }

    /// Keeps the last `most` moves of each step from here on, for a picture of the tokens. Without this call none is kept.
    pub fn keep_moves(&mut self, most: usize) {
        self.state.moves.keep(most);
    }

    /// The moves of the last step, the newest last.
    #[must_use]
    pub fn moves(&self) -> &[Move] {
        self.state.moves.all()
    }

    /// The results so far. They are final when [`Progress::ended`] says how the run ended, and only then have notes.
    #[must_use]
    pub fn results(&self) -> Results {
        let state = &self.state;
        state.book.results(self.plan.level, state.now, state.end.how(), state.pools.results(state.now), notes::notes(&self.plan, state))
    }

    /// The time as a share of the duration, else the arrivals of which nothing is left as a share of all. `None` where neither is known.
    fn share(&self) -> Option<f64> {
        if let Some(duration) = self.state.end.at().filter(|duration| *duration > Ticks::ZERO) {
            return Some(exact(self.state.now.0) / exact(duration.0));
        }
        let all = self.state.arrivals.all().filter(|all| *all > 0)?;
        Some((exact(self.state.cases.over()) / exact(all)).min(1.0))
    }
}

/// The event gateways of `model` at which the events after them race, so that the shares of their flows count at the first level alone. None for a model that a run
/// cannot be made of.
#[must_use]
pub fn racing_gateways(model: &Model, scenario: &Scenario, level: Level) -> Vec<NodeId> {
    let Ok((graph, _)) = checked(model, scenario, level) else { return Vec::new() };
    Plan::new(model.clone(), scenario.clone(), graph, level).races.gateways()
}

/// One event of the run.
fn happens(plan: &Plan, state: &mut State, at: Ticks, event: Event) {
    end::moves_clock(state, at);
    state.events += 1;
    match event {
        Event::Arrival(node) => arrivals::arrives(plan, state, node),
        Event::Comes(visit) => enter::comes(plan, state, visit.place),
        Event::Ends(visit) => enter::ends(plan, state, visit.place),
        Event::Sends { from, case, left } => messages::comes(plan, state, from, case, left),
        Event::Due(visit) if state.live.token(visit.place).is_some_and(|token| plan.races.are_after(token.node)) => {
            race::is_due(plan, state, visit.place);
        }
        Event::Due(visit) => boundary::is_due(plan, state, visit.place),
    }
    inclusive::settle(plan, state);
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/sim/src/run/tests.rs"]
mod tests;
