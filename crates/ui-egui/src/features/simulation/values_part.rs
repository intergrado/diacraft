//! The values of the shapes selected in the Simulation pane, in the order of the table of values. Values of a level above the chosen one stand in a fold.

use diacraft_i18n::{reason, tl};
use egui::{CollapsingHeader, RichText, Ui};

use super::finding_rows::line;
use super::values::{Key, Shown};
use crate::app::DiacraftApp;
use crate::features::comments::text_button;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

impl DiacraftApp {
    /// The foot of the pane: the values that the shapes selected take in the scenario. Nothing with nothing selected.
    pub(super) fn simulation_values_part(&mut self, ui: &mut Ui, t: &Tokens) {
        let Some(checked) = self.simulation_checked() else { return };
        let Some(shown) = self.simulation_values_shown(&checked) else { return };
        // i18n: The heading over the times, shares, costs and resources of the shapes selected, in the Simulation pane.
        widgets::dim_heading(ui, t, tl!("Values"));
        if let Some(error) = &shown.error {
            line(ui, error, t.notice_text);
            return;
        }
        let (here, above): (Vec<Key>, Vec<Key>) = shown.keys().into_iter().partition(|key| key.level() <= checked.level);
        for key in &here {
            self.value_row(ui, t, &shown, *key);
        }
        if !above.is_empty() {
            self.values_above_the_level(ui, t, &shown, &above);
        }
        self.flow_rows(ui, t, &shown);
        self.values_left_over(ui, t, &shown);
        if !explain_content(ui, t, &shown) && here.is_empty() && above.is_empty() && shown.gateway.is_none() && shown.left_over().is_empty() {
            line(ui, nothing_to_take(&shown), t.text_dim);
        }
    }

    /// The values that the chosen level does not read, closed until a person opens them.
    fn values_above_the_level(&mut self, ui: &mut Ui, t: &Tokens, shown: &Shown, keys: &[Key]) {
        // i18n: A fold of the Simulation pane: the values that the chosen level of the simulation does not read.
        let title = RichText::new(tl!("Not used at this level")).font(theme::font(size::LABEL)).color(t.text_dim);
        let fold = CollapsingHeader::new(title).id_salt("simulation.values.above").default_open(false).show(ui, |ui| {
            for key in keys {
                self.value_row(ui, t, shown, *key);
            }
        });
        self.note("simulation.values.above", fold.header_response.rect, true);
    }

    /// One value: its editor, and the reason when what is held of it cannot be used.
    fn value_row(&mut self, ui: &mut Ui, t: &Tokens, shown: &Shown, key: Key) {
        match key {
            Key::Time | Key::Interval => self.time_editor(ui, t, shown, key),
            Key::Needs => self.needs_editor(ui, t, shown),
            Key::Arrivals | Key::Probability | Key::Cost => self.value_number_row(ui, t, shown, key),
        }
        if key != Key::Needs
            && let Some(what) = shown.common(key).unusable
        {
            line(ui, &reason(&what), t.notice_text);
        }
    }

    /// What is held of a value that the shapes selected do not take, with why and Clear.
    fn values_left_over(&mut self, ui: &mut Ui, t: &Tokens, shown: &Shown) {
        for (key, what) in shown.left_over() {
            line(ui, &format!("{}: {}", key.label(false), reason(&what)), t.notice_text);
            // i18n: A button under a value of a simulation: takes the value of this scenario out.
            let button = text_button(ui, t, tl!("Clear"), true);
            self.note(format!("simulation.value.{}.clear", key.word()), button.rect, true);
            if button.clicked() {
                self.clear_value(key, shown.asked.page, &shown.asked.ids);
            }
        }
    }
}

/// Says why a sub-process with content takes no processing time. → whether it said so.
fn explain_content(ui: &mut Ui, t: &Tokens, shown: &Shown) -> bool {
    let has_content = shown.items.iter().any(|item| item.kind == "sub_process" && !item.takes.contains(&Key::Time));
    if has_content {
        // i18n: A sub-process that holds a process of its own takes no time of its own in a simulation.
        line(ui, tl!("It holds activities of its own, so their times count, not one of its own."), t.text_dim);
    }
    has_content
}

/// Why no value can be typed for the shapes selected.
fn nothing_to_take(shown: &Shown) -> &'static str {
    if shown.asked.ids.len() == 1 {
        // i18n: The shape selected has no values in a simulation.
        tl!("It takes no value in a simulation.")
    } else {
        // i18n: The shapes selected have no value of a simulation that all of them take.
        tl!("The shapes selected take no value in common.")
    }
}
