//! What `window.state` answers of the simulation view.

use diacraft_engine::simulation::{Ended, Limit, Weight};
use serde_json::{Value, json};

use super::level_choice::number_of;
use super::running::Running;
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The part `simulation` of the window state. Every field is there with the view off too: what there is nothing to tell of is null, a count of it 0.
    pub(crate) fn simulation_state(&self) -> Value {
        let state = &self.ui.simulation;
        let checked = self.simulation_checked_now();
        let count = |weight| checked.map_or(0, |checked| checked.count(weight));
        let run = state.run.as_ref();
        let progress = run.map(|run| run.run.progress());
        json!({
            "on": state.on(),
            "page": state.page,
            "scenario": checked.and_then(|checked| checked.scenario.as_ref()).map(|scenario| scenario.id.as_str()),
            "level": checked.map(|checked| checked.level),
            "stops": count(Weight::Stops),
            "missing": count(Weight::Missing),
            "warns": count(Weight::Warns),
            "running": state.goes_on(),
            "paused": run.is_some_and(Running::is_paused),
            "events": progress.map_or(0, |progress| progress.events),
            "created": progress.map_or(0, |progress| progress.created),
            "completed": progress.map_or(0, |progress| progress.completed),
            "ended": progress.and_then(|progress| progress.ended).map(ended_word),
            "old": run.is_some_and(|run| self.is_old(run)),
            "results": state.on() && state.results.is_shown,
            "table": state.results.table_word(),
            "sort": state.results.sorted().map(|(column, _)| column),
            "descending": state.results.sorted().is_some_and(|(_, is_descending)| is_descending),
            "counters": self.simulation_counters_state(),
            "watching": state.pace.watching,
            "speed": state.pace.speed(),
            "dots": state.pace.dots,
        })
    }

    /// Whether the drawing has changed since the run was made. The level and the scenario are part of the drawing.
    pub(super) fn is_old(&self, run: &Running) -> bool {
        run.revision != self.session.revision() || self.ui.simulation.level.is_some_and(|level| level != number_of(run.level))
    }
}

/// The words of `simulation.run` for how a run ended.
fn ended_word(ended: Ended) -> &'static str {
    match ended {
        Ended::Done => "done",
        Ended::Duration => "duration",
        Ended::Stopped => "stopped",
        Ended::Limit(Limit::Tokens) => "limit_tokens",
        Ended::Limit(Limit::Events) => "limit_events",
        Ended::Limit(Limit::Time) => "limit_time",
    }
}
