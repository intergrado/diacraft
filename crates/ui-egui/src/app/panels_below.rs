//! The panels that lie below the drawing over its whole width.

use egui::{Context, Ui};

use super::DiacraftApp;
use crate::window::theme::Tokens;

impl DiacraftApp {
    /// The panels below the drawing that are open. The first drawn is the lowest: the External Data window, and over it the results of a simulation.
    pub(super) fn panels_below(&mut self, ui: &mut Ui, tokens: Tokens) {
        // The height of the window's middle before any of them: the drawing keeps a third of it.
        let band = ui.available_height();
        self.external_data_below(ui, tokens);
        self.simulation_results_below(ui, tokens, band);
        self.tell_of_the_run(ui);
    }

    /// A press outside a panel below the drawing takes the keyboard from it. Called when the window has been drawn.
    pub(super) fn panels_below_focus_update(&mut self, ctx: &Context) {
        self.external_data_focus_update(ctx);
        self.simulation_results_focus_update(ctx);
    }

    /// The keys of the panel below the drawing that has the keyboard.
    pub(super) fn run_panels_below_keys(&mut self, ctx: &Context) {
        self.run_external_data_keys(ctx);
        self.run_simulation_results_keys(ctx);
    }
}
