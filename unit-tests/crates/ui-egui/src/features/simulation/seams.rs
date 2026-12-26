//! What tests set and read of the simulation view.

use std::any::Any;
use std::sync::Arc;

use super::counters::pace::Pace;
use super::portion::Portion;
use crate::app::DiacraftApp;

/// A token on the page on view: the flow's shape, where on the page it is, and the line it moves on.
type Dot = (u32, (f64, f64), Vec<(f64, f64)>);

impl DiacraftApp {
    /// Lets a pass of the window work through `times` times `events` events of a run, and no more.
    pub fn set_simulation_portion(&mut self, events: u32, times: u32) {
        self.ui.simulation.portion = Portion { events, times };
    }

    /// The most events that a pass of the window works through.
    pub fn simulation_pass_limit(&self) -> u64 {
        let portion = self.ui.simulation.portion;
        u64::from(portion.events) * u64::from(portion.times)
    }

    /// The results of the last run in words, to be held against those of another. None while there are none.
    pub fn simulation_results_words(&self) -> Option<String> {
        self.ui.simulation.run.as_ref()?.results.as_ref().map(|results| format!("{results:?}"))
    }

    /// The answer of the check that the window keeps. Two that are the same `Arc` are of one reading.
    pub fn simulation_check_kept(&self) -> Option<Arc<dyn Any>> {
        self.ui.simulation.checked.clone().map(|checked| checked as Arc<dyn Any>)
    }

    /// The number of the flow that the pane lights on the page.
    pub fn simulation_lit_flow(&self) -> Option<u32> {
        self.ui.simulation.lit.map(|(_, id)| id)
    }

    /// Reads and shows numbers as a person of the region `tag` writes them.
    pub fn set_simulation_number_region(&mut self, tag: &str) {
        let format = diacraft_i18n::Format::from_tag(tag);
        self.ui.simulation.numbers = Some(Arc::new(format));
    }

    /// The words of the status line.
    pub fn simulation_status_words(&self) -> String {
        super::status_words::status(self.ui.simulation.run.as_ref())
    }

    /// Watches runs at the place `at` of the paces, with or without the tokens that move; with `watching` false a run goes as fast as it can.
    pub fn set_simulation_pace(&mut self, watching: bool, at: usize, dots: bool) {
        self.ui.simulation.pace = Pace { watching, at, dots };
    }

    /// How many tokens are on their way.
    pub fn simulation_dot_count(&self) -> usize {
        let now = self.clock.now();
        self.ui.simulation.run.as_ref().map_or(0, |run| run.dots.on_the_way(now).count())
    }

    /// What the badge under the shape `id` of the page on view tells; none where it has none.
    pub fn simulation_badge_words(&self, id: u32) -> Option<String> {
        let cx = self.ui.page.and_then(|page| self.cx_of(page))?;
        self.simulation_badges(&cx, |_| 0.0).into_iter().find(|one| one.id == id).map(|one| one.words())
    }

    /// The tokens on the page on view: the flow's shape, where on the page each is, and the line it moves on.
    pub fn simulation_dots(&self) -> Vec<Dot> {
        let Some(cx) = self.ui.page.and_then(|page| self.cx_of(page)) else { return Vec::new() };
        self.simulation_dots_on(&cx).into_iter().map(|(flow, at, line)| (flow, at, line.to_vec())).collect()
    }
}
