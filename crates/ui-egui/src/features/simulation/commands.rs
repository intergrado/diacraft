//! The window's commands of the simulation, and whether each can run now.

use diacraft_engine::simulation::{NotRun, Run, Weight, prepare};
use diacraft_engine::{EngineError, Result};
use diacraft_i18n::tl;
use serde_json::{Map, Value};

use super::level_choice::level_of;
use super::running::Running;
use crate::app::DiacraftApp;
use crate::commands::{bad, flag, optional_text};
use crate::ribbon::spec::Ctl;

/// The command of the view and that of the run. The third shows the results.
pub(super) const VIEW: &str = "window.simulation";
pub(super) const RUN: &str = "window.simulationRun";

/// What `window.simulationRun` does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    /// Begins a run, or lets the one that is held go on.
    Start,
    Pause,
    Stop,
}

impl Action {
    fn from_word(word: &str) -> Option<Action> {
        match word {
            "start" => Some(Action::Start),
            "pause" => Some(Action::Pause),
            "stop" => Some(Action::Stop),
            _ => None,
        }
    }
}

impl DiacraftApp {
    /// Whether the command `id` of the simulation can run now, and if not why.
    pub(crate) fn simulation_enabled(&self, id: &str) -> std::result::Result<(), String> {
        if id == VIEW { self.simulation_view_verdict() } else { self.simulation_is_on() }
    }

    /// The verdict of the ribbon's Run, Pause and Stop, which share one command. `None` for another control.
    pub(crate) fn simulation_verdict(&self, ctl: &Ctl) -> Option<std::result::Result<(), String>> {
        if ctl.command != Some(RUN) {
            return None;
        }
        let args: Value = serde_json::from_str(ctl.args).unwrap_or(Value::Null);
        // The table names Run; the button is Pause while a run goes on.
        let named = args["action"].as_str().and_then(Action::from_word)?;
        Some(self.simulation_run_verdict(if named == Action::Start && self.simulation_goes_on() { Action::Pause } else { named }))
    }

    /// Runs the command `id` of the simulation.
    pub(crate) fn simulation_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<()> {
        match id {
            VIEW if flag(id, p, "on")?.unwrap_or(!self.ui.simulation.on()) => self.open_simulation()?,
            VIEW => self.close_simulation(),
            RUN => {
                let word = optional_text(id, p, "action")?.ok_or_else(|| bad(id, "`action` is needed: start, pause or stop"))?;
                let action = Action::from_word(word).ok_or_else(|| bad(id, "`action` must be start, pause or stop"))?;
                self.simulation_run(action)?;
            }
            _ => self.simulation_results_command(p)?,
        }
        Ok(())
    }

    /// Whether a run goes on, so that Run reads Pause.
    pub(crate) fn simulation_goes_on(&self) -> bool {
        self.ui.simulation.goes_on()
    }

    /// Whether the table of results is shown below the drawing.
    pub(crate) fn simulation_results_shown(&self) -> bool {
        self.ui.simulation.on() && self.ui.simulation.results.is_shown
    }

    /// Whether `action` can be done now, and if not why. Run says the first thing that stops a run.
    pub(super) fn simulation_run_verdict(&self, action: Action) -> std::result::Result<(), String> {
        self.simulation_is_on()?;
        let state = &self.ui.simulation;
        match action {
            Action::Start if state.goes_on() => Err(tl!("The simulation runs already.").to_owned()),
            Action::Start if state.is_under_way() => Ok(()),
            Action::Start => self.simulation_checked_now().and_then(|checked| checked.stop()).map_or(Ok(()), |why| Err(why.to_owned())),
            Action::Pause if state.goes_on() => Ok(()),
            Action::Stop if state.is_under_way() => Ok(()),
            Action::Pause | Action::Stop => Err(tl!("No simulation runs.").to_owned()),
        }
    }

    fn simulation_is_on(&self) -> std::result::Result<(), String> {
        if self.ui.simulation.on() { Ok(()) } else { Err(tl!("Open the simulation view first.").to_owned()) }
    }

    fn simulation_run(&mut self, action: Action) -> Result<()> {
        // The check may be of a revision before the call.
        self.simulation_checked();
        self.simulation_run_verdict(action).map_err(refused)?;
        match action {
            Action::Start if self.ui.simulation.is_under_way() => self.hold_the_run(false),
            Action::Start => self.begin_a_run()?,
            Action::Pause => self.hold_the_run(true),
            Action::Stop => {
                if let Some(run) = &mut self.ui.simulation.run {
                    run.stop();
                }
            }
        }
        Ok(())
    }

    fn hold_the_run(&mut self, is_paused: bool) {
        if let Some(run) = &mut self.ui.simulation.run {
            run.hold(is_paused);
        }
    }

    /// Makes a run of the page with the scenario and the level that were checked. The next pass takes its first steps.
    fn begin_a_run(&mut self) -> Result<()> {
        let (Some(checked), Some(page), Some(doc)) = (self.simulation_checked(), self.ui.simulation.page, self.session.document()) else {
            return Err(refused(tl!("Open the simulation view first.").to_owned()));
        };
        let level = level_of(checked.level);
        let scenario = checked.scenario.as_ref();
        let prepared = prepare(doc, page, scenario.map(|one| one.id.as_str()), level).map_err(|problem| refused(problem.message))?;
        let run = Run::new(prepared.model.clone(), prepared.scenario.clone(), level).map_err(|why| refused(words_of(why)))?;
        let of = (page, level, self.session.revision());
        let mut running = Running::new(prepared, run, of, scenario.map(|one| one.name.clone()), self.clock.now());
        running.scenario_id = scenario.map(|one| one.id.clone());
        self.ui.simulation.run = Some(running);
        // i18n: A screen reader says it when a simulation of a process begins.
        tl!("The simulation has started.").clone_into(&mut self.ui.simulation.said);
        Ok(())
    }
}

fn refused(reason: String) -> EngineError {
    EngineError::Disabled { cmd: RUN.to_owned(), reason }
}

/// Why there is no run: the first thing that stops it.
fn words_of(why: NotRun) -> String {
    match why {
        NotRun::Refused(refusal) => refusal.to_string(),
        NotRun::Stopped(findings) => {
            findings.into_iter().find(|finding| finding.weight == Weight::Stops).map_or_else(String::new, |finding| finding.words)
        }
    }
}
