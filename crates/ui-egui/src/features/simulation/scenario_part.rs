//! The scenario in the Simulation pane.

use diacraft_i18n::{reason, tl};
use egui::Ui;
use serde_json::json;

use super::checked::Checked;
use super::finding_rows::line;
use super::level_choice::LEAST;
use crate::app::DiacraftApp;
use crate::features::comments::text_button;
use crate::window::theme::Tokens;
use crate::window::widgets;

impl DiacraftApp {
    /// The top of the pane: which scenario is checked and run. A drawing without one can run on the values of its shapes.
    pub(super) fn simulation_scenario_part(&mut self, ui: &mut Ui, t: &Tokens, checked: &Checked) {
        // i18n: The heading over the name of the scenario that a simulation runs with: a named set of values, such as "Peak season".
        widgets::dim_heading(ui, t, tl!("Scenario"));
        if let Some(why) = &checked.unreadable {
            line(ui, &reason(why), t.notice_text);
            return;
        }
        if checked.scenario.is_some() {
            self.scenario_choice(ui, checked);
            return;
        }
        line(ui, tl!("This drawing has no scenario yet."), t.text);
        // i18n: A button: makes the first scenario of a drawing, a named set of values that a simulation runs with.
        let button = text_button(ui, t, tl!("New Scenario"), true);
        self.note("simulation.newScenario", button.rect, true);
        if button.clicked() {
            self.add_the_first_scenario(checked.level);
        }
    }

    /// Makes a scenario, which takes over the level chosen for the drawing.
    fn add_the_first_scenario(&mut self, level: u8) {
        let added = self.execute("simulation.scenario_add", &json!({})).map(|answer| answer["scenario"].as_str().map(str::to_owned));
        match added {
            Ok(scenario) => {
                self.ui.simulation.scenario.clone_from(&scenario);
                if self.ui.simulation.level.take().is_some_and(|chosen| chosen != LEAST) {
                    self.execute_or_say("simulation.scenario_set", &json!({"scenario": scenario, "level": level}));
                }
            }
            Err(why) => self.say_failure(&why),
        }
    }
}
