//! What the panel of the results shows: the lines over the table and the table, or why there are no results yet.

use egui::{Id, Label, Rect, RichText, Ui, UiBuilder};

use super::data::ResultsData;
use crate::app::DiacraftApp;
use crate::features::simulation::status_words;
use crate::window::theme::{self, Tokens, size};

impl DiacraftApp {
    /// What the panel shows in `area`.
    pub(in crate::features::simulation) fn simulation_results_content(&mut self, ui: &mut Ui, t: &Tokens, area: Rect) {
        let mut inner = ui.new_child(UiBuilder::new().scope_id(Id::unique("simulation_results_content")).max_rect(area));
        inner.set_clip_rect(area.intersect(ui.clip_rect()));
        let Some(data) = self.ui.simulation.results.data.clone() else {
            let words = status_words::status(self.ui.simulation.run.as_ref());
            inner.add(Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
            return;
        };
        self.simulation_results_head(&mut inner, t, &data);
        let rest = inner.available_rect_before_wrap();
        self.simulation_results_table(&mut inner, t, rest);
    }

    /// Makes the tables of the results of the run, once for each run that ends.
    pub(in crate::features::simulation) fn refresh_simulation_results(&mut self) {
        let run = self.ui.simulation.run.as_ref();
        let view = &mut self.ui.simulation.results;
        let Some((run, results)) = run.and_then(|run| Some((run, run.results.as_ref()?))) else {
            view.data = None;
            view.order = None;
            return;
        };
        if view.data.as_ref().is_some_and(|data| data.is_of(results)) {
            return;
        }
        if let Some(data) = ResultsData::of(run) {
            view.take(data);
        }
    }
}
