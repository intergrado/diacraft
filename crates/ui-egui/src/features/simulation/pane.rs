//! The Simulation pane: from the top down the scenario, the level, the run with its status, what the check found, the resources, and the values of what is selected.

use diacraft_i18n::{reason, tl};
use egui::{Rect, Ui};
use serde_json::json;

use super::commands::{self, Action};
use super::finding_rows::line;
use super::status_words;
use crate::app::DiacraftApp;
use crate::features::comments::text_button;
use crate::help::ScreenTips as _;
use crate::window::theme::Tokens;
use crate::window::widgets::live_region;

/// The room between two parts of the pane.
const GAP: f32 = 10.0;

impl DiacraftApp {
    /// The pane's body.
    pub(crate) fn simulation_body(&mut self, ui: &mut Ui, t: &Tokens) {
        let Some(checked) = self.simulation_checked() else {
            self.simulation_is_off(ui, t);
            return;
        };
        self.simulation_page_line(ui, t);
        self.simulation_scenario_part(ui, t, &checked);
        ui.add_space(GAP);
        self.simulation_levels(ui, t, &checked);
        ui.add_space(GAP);
        self.simulation_run_buttons(ui, t);
        self.simulation_pace_part(ui, t);
        self.simulation_status_line(ui, t);
        ui.add_space(GAP);
        self.simulation_findings(ui, t, &checked);
        ui.add_space(GAP);
        self.simulation_resources(ui, t, &checked);
        ui.add_space(GAP);
        self.simulation_values_part(ui, t);
    }

    /// What a screen reader says of the run when it starts and when it ends, with the pane closed too. Called in every frame that shows the drawing.
    pub(crate) fn tell_of_the_run(&self, ui: &Ui) {
        if self.ui.simulation.on() {
            live_region(ui.ctx(), "simulation.status", ui.max_rect().left_top(), &self.ui.simulation.said);
        }
    }

    /// The pane without the view, which a person can open on its own.
    fn simulation_is_off(&mut self, ui: &mut Ui, t: &Tokens) {
        let verdict = self.simulation_view_verdict();
        line(
            ui,
            // i18n: The words of the empty pane in which a process is checked and run.
            tl!("Open the simulation view to check the process on this page and run it. The drawing cannot be changed while the view is open."),
            t.text_dim,
        );
        ui.add_space(4.0);
        // i18n: A button and a tile: the view in which a process is checked and run.
        let button = text_button(ui, t, tl!("Simulation View"), verdict.is_ok());
        self.note("simulation.view", button.rect, verdict.is_ok());
        let is_pressed = button.clicked();
        if let Err(why) = verdict {
            button.disabled_screen_tip(reason(&why).into_owned());
        } else if is_pressed {
            self.execute_or_say(commands::VIEW, &json!({"on": true}));
        }
    }

    /// Says which page the view is of when another is shown, and offers to take that.
    fn simulation_page_line(&mut self, ui: &mut Ui, t: &Tokens) {
        let page = self.ui.simulation.page;
        if page == self.current_page() {
            return;
        }
        let Some(name) = page.and_then(|page| self.session.document()?.page(page).map(|page| page.name.clone())) else { return };
        // i18n: The process on the page of that name is checked and run while another page is shown.
        line(ui, &tl!("This is the process on the page {name}.").replace("{name}", &name), t.text);
        // i18n: A button: checks and runs the process on the page that is shown now.
        let button = text_button(ui, t, tl!("Use This Page"), true);
        self.note("simulation.thisPage", button.rect, true);
        if button.clicked() {
            self.execute_or_say(commands::VIEW, &json!({"on": true}));
        }
        ui.add_space(GAP);
    }

    /// Run, Pause and Stop, each quiet while there is nothing for it to do. The tip of one that is quiet says why.
    fn simulation_run_buttons(&mut self, ui: &mut Ui, t: &Tokens) {
        let actions = [
            // i18n: A button: starts the simulation of a process, or lets one that is held go on.
            (Action::Start, "start", tl!("Run")),
            // i18n: A button: holds the simulation of a process.
            (Action::Pause, "pause", tl!("Pause")),
            // i18n: A button: ends the simulation of a process.
            (Action::Stop, "stop", tl!("Stop")),
        ];
        let mut pressed = None;
        ui.horizontal_wrapped(|ui| {
            for (action, word, label) in actions {
                let verdict = self.simulation_run_verdict(action);
                let button = text_button(ui, t, label, verdict.is_ok());
                self.note(format!("simulation.{word}"), button.rect, verdict.is_ok());
                if button.clicked() && verdict.is_ok() {
                    pressed = Some(word);
                }
                if let Err(why) = verdict {
                    button.disabled_screen_tip(reason(&why).into_owned());
                }
            }
        });
        if let Some(word) = pressed {
            self.execute_or_say(commands::RUN, &json!({"action": word}));
        }
    }

    /// How the run stands, and whether the drawing has changed since it was made.
    fn simulation_status_line(&mut self, ui: &mut Ui, t: &Tokens) {
        let run = self.ui.simulation.run.as_ref();
        let words = status_words::status(run);
        let is_old = run.is_some_and(|run| self.is_old(run));
        let top = ui.cursor().left_top();
        line(ui, &words, t.text);
        if is_old {
            // i18n: The results of a simulation that are shown were made before the last change of the drawing.
            line(ui, tl!("The drawing has changed since this run."), t.notice_text);
        }
        self.note("simulation.status", Rect::from_two_pos(top, egui::pos2(ui.max_rect().right(), ui.cursor().top())), true);
    }
}
