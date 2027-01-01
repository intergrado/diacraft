//! The panels that lie above and below the drawing over its whole width.

use egui::{Context, Ui};

use super::DiacraftApp;
use crate::window::theme::Tokens;

impl DiacraftApp {
    /// The panels above and below the drawing that are open: the docks of the panes, and over the lower one the results of a simulation. The first drawn below is the lowest.
    pub(super) fn panels_below(&mut self, ui: &mut Ui, tokens: Tokens) {
        // The height of the window's middle before any of them: the drawing keeps a third of it.
        let band = ui.available_height();
        self.docks_above_and_below(ui, tokens);
        self.simulation_results_below(ui, tokens, band);
        self.tell_of_the_run(ui);
    }

    /// A press outside a panel below the drawing takes the keyboard from it. Called when the window has been drawn.
    pub(super) fn panels_below_focus_update(&mut self, ctx: &Context) {
        // Outside the program's window its own pass does this (`inner_window/outside/pass.rs`).
        if self.external_data_is_here() {
            self.external_data_focus_update(ctx);
        }
        self.simulation_results_focus_update(ctx);
    }

    /// The keys of the panel below the drawing that has the keyboard.
    pub(super) fn run_panels_below_keys(&mut self, ctx: &Context) {
        if self.external_data_is_here() {
            self.run_external_data_keys(ctx);
        }
        self.run_simulation_results_keys(ctx);
    }
}
