//! The choice of scenario at the top of the Simulation pane, with its menu: New, Copy, Settings and Delete.

use diacraft_i18n::{filled, tc, tl, tn};
use egui::{Context, Ui};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::dialogs::ask::Card;
use crate::features::simulation::checked::{Checked, Listed};
use crate::help::ScreenTips as _;
use crate::window::theme::Tokens;
use crate::window::widgets;

/// The keys of `simulation.values` that are a value of an element or a resource.
const VALUE_KEYS: [&str; 8] = ["arrivals", "probability", "interval", "time", "cost", "needs", "quantity", "unit_cost"];

/// The question whether a scenario that holds values is to be deleted.
pub(crate) struct ScenarioDeletion {
    generation: u64,
    scenario: String,
    name: String,
    /// How many values the scenario holds itself, none when they cannot be counted.
    values: Option<u64>,
}

/// What the menu of the choice asks for.
#[derive(Clone, Copy)]
enum Action {
    New,
    Copy,
    Settings,
    Delete,
}

impl DiacraftApp {
    /// The list of the scenarios, by name, with the menu of the chosen one beside it.
    pub(in crate::features::simulation) fn scenario_choice(&mut self, ui: &mut Ui, checked: &Checked) {
        let Some(chosen) = checked.scenario.clone() else { return };
        let mut pick = None;
        let mut action = None;
        ui.horizontal(|ui| {
            pick = self.scenario_list(ui, checked, &chosen);
            action = self.scenario_menu(ui);
        });
        if let Some(id) = pick {
            self.ui.simulation.scenario = Some(id);
        }
        if let Some(action) = action {
            self.act_on_scenario(action, &chosen);
        }
    }

    /// The list. → the id of the scenario that was picked in it.
    fn scenario_list(&mut self, ui: &mut Ui, checked: &Checked, chosen: &Listed) -> Option<String> {
        let mut pick = None;
        let width = (ui.available_width() - 40.0).max(80.0);
        let combo = egui::ComboBox::from_id_salt("simulation_scenario").selected_text(chosen.name.as_str()).width(width).show_ui(ui, |ui| {
            for one in &checked.scenarios {
                let item = ui.selectable_label(one.id == chosen.id, one.name.as_str());
                self.note(format!("simulation.scenario.pick.{}", one.id), item.rect, true);
                if item.clicked() {
                    pick = Some(one.id.clone());
                }
            }
            for (at, name) in checked.results.iter().enumerate() {
                // i18n: In the list of the scenarios of a simulation: the results that a run of the scenario of that name gave, which a file holds.
                let words = filled(tl!("Results of {name}"), &[("name", name.as_str())]);
                let item = ui.add_enabled_ui(false, |ui| ui.selectable_label(false, words)).inner;
                self.note(format!("simulation.scenario.results.{at}"), item.rect, false);
                // i18n: Why the results of a run in the list of scenarios cannot be chosen.
                item.disabled_screen_tip(tl!("It holds the results of a run. Choose another scenario."));
            }
        });
        let named = format!("{}: {}", tl!("Scenario"), chosen.name);
        combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, &named));
        self.note("simulation.scenario", combo.response.rect, true);
        pick
    }

    fn scenario_menu(&mut self, ui: &mut Ui) -> Option<Action> {
        let mut action = None;
        let menu = ui.button("...");
        // i18n: A button: opens the menu of the chosen scenario of a simulation.
        widgets::name_button(&menu, true, tl!("Scenario menu"));
        self.note("simulation.scenario.menu", menu.rect, true);
        egui::Popup::menu(&menu).show(|ui| {
            let items = [
                // i18n: Menu item: makes a new scenario of a simulation, which holds no values yet.
                (Action::New, "new", tc!("simulation.scenario", "New")),
                // i18n: Menu item: makes a new scenario of a simulation that holds the values of the chosen one.
                (Action::Copy, "copy", tl!("Copy")),
                // i18n: Menu item: opens the settings of the chosen scenario of a simulation.
                (Action::Settings, "settings", tl!("Settings...")),
                // i18n: Menu item: deletes the chosen scenario of a simulation.
                (Action::Delete, "delete", tl!("Delete")),
            ];
            for (what, word, label) in items {
                let item = ui.button(label);
                self.note(format!("simulation.scenario.{word}"), item.rect, true);
                if item.clicked() {
                    action = Some(what);
                }
            }
        });
        action
    }

    fn act_on_scenario(&mut self, action: Action, chosen: &Listed) {
        match action {
            Action::New => self.add_scenario(json!({})),
            Action::Copy => self.add_scenario(json!({"copy_of": chosen.id})),
            Action::Settings => self.execute_or_say("window.scenarioSettings", &json!({"scenario": chosen.id})),
            Action::Delete => self.delete_or_ask(chosen),
        }
    }

    /// Makes a scenario and chooses it.
    fn add_scenario(&mut self, params: Value) {
        match self.execute("simulation.scenario_add", &params) {
            Ok(answer) => self.ui.simulation.scenario = answer["scenario"].as_str().map(str::to_owned),
            Err(why) => self.say_failure(&why),
        }
    }

    /// Deletes `chosen` at once when it holds no value of its own, and asks first when it does.
    fn delete_or_ask(&mut self, chosen: &Listed) {
        let listed = self.execute("simulation.scenarios", &json!({})).unwrap_or(Value::Null);
        let all = listed["scenarios"].as_array().map(Vec::as_slice).unwrap_or_default();
        let entries = all.iter().find(|one| one["scenario"].as_str() == Some(chosen.id.as_str())).and_then(|one| one["entries"].as_u64());
        // One that another takes values from cannot be deleted, which the engine says without a question first.
        let is_taken_from = all.iter().any(|one| one["inherits"].as_str() == Some(chosen.id.as_str()));
        if entries == Some(0) || is_taken_from {
            self.delete_scenario(&chosen.id);
            return;
        }
        let values = self.values_of_its_own(&chosen.id);
        self.ui.scenario_deletion =
            Some(ScenarioDeletion { generation: self.ui.generation, scenario: chosen.id.clone(), name: chosen.name.clone(), values });
    }

    /// How many values the scenario holds itself. None when the answer does not hold them all, or holds none that can be read.
    fn values_of_its_own(&mut self, id: &str) -> Option<u64> {
        let answer = self.execute("simulation.values", &json!({"scenario": id})).ok()?;
        if answer["more"].as_bool() == Some(true) {
            return None;
        }
        let own = |one: &Value| VALUE_KEYS.iter().filter(|key| one[**key]["from"].as_str() == Some("scenario")).count();
        let count: usize = answer["values"].as_array().into_iter().flatten().map(own).sum();
        u64::try_from(count).ok().filter(|count| *count > 0)
    }

    fn delete_scenario(&mut self, id: &str) {
        if let Err(why) = self.execute("simulation.scenario_delete", &json!({"scenario": id})) {
            self.say_failure(&why);
        }
    }

    /// The card that asks before a scenario with values is deleted.
    pub(crate) fn scenario_delete_card(&mut self, ctx: &Context, t: Tokens) {
        let Some(asked) = &self.ui.scenario_deletion else { return };
        if asked.generation != self.ui.generation {
            self.ui.scenario_deletion = None;
            return;
        }
        let name = [("name", asked.name.as_str())];
        let heading = match asked.values {
            // i18n: The question of the card that deletes a scenario of a simulation: its name, and how many values it holds.
            Some(n) => filled(&tn!(n, "Delete {name} and its {n} value?", "Delete {name} and its {n} values?"), &name),
            // i18n: The question of the card that deletes a scenario of a simulation: its name. It holds values that cannot be counted.
            None => filled(tl!("Delete {name} and its values?"), &name),
        };
        let card = Card {
            id: "card_delete_scenario",
            heading: &heading,
            // i18n: Under the question whether a scenario of a simulation is to be deleted.
            detail: tl!("Undo brings it back."),
            buttons: &[(tl!("Delete"), "scenario_delete.ok", true), (tl!("Cancel"), "scenario_delete.cancel", true)],
            cancel: 1,
            enter: true,
        };
        let Some(answer) = self.show_card(ctx, t, &card) else { return };
        if let Some(asked) = self.ui.scenario_deletion.take()
            && answer == 0
        {
            self.delete_scenario(&asked.scenario);
        }
        ctx.request_repaint();
    }
}
