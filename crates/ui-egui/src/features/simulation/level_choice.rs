//! The three levels of a simulation as one choice.

use diacraft_engine::simulation::Level;
use diacraft_i18n::{n_, tl};
use egui::{CornerRadius, EventFilter, Id, Key, Modifiers, Sense, Stroke, StrokeKind, Ui, vec2};
use serde_json::json;

use super::checked::Checked;
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, label_colour};

/// The first level, which a drawing without a scenario begins at.
pub(super) const LEAST: u8 = 1;

/// A level by its number, with its name and what it looks at.
const LEVELS: [(u8, &str, &str); 3] = [
    (
        1,
        // i18n: The first of the three levels of a simulation of a process.
        n_!("Process validation"),
        // i18n: What the first level of a simulation looks at. A token stands for one case, such as one order, that goes through the process.
        n_!("Follows each token through the process by the shares of its ways. All times are 0."),
    ),
    (
        2,
        // i18n: The second level of a simulation of a process.
        n_!("Time analysis"),
        // i18n: What the second level of a simulation looks at. A token stands for one case that goes through the process.
        n_!("Adds times: how long a token takes when nobody has to wait."),
    ),
    (
        3,
        // i18n: The third level of a simulation of a process. The resources are people and tools.
        n_!("Resource analysis"),
        // i18n: What the third level of a simulation looks at. A token stands for one case that goes through the process.
        n_!("Adds people and tools: how long tokens wait for them, and what they cost."),
    ),
];

/// The height of one level's row, in points.
const ROW_H: f32 = 24.0;

impl DiacraftApp {
    /// The levels, one marked. Tab reaches the one that is marked, and the arrow keys mark another, as in any group of round choices.
    pub(super) fn simulation_levels(&mut self, ui: &mut Ui, t: &Tokens, checked: &Checked) {
        let mut chosen = None;
        // i18n: The heading of the three levels of a simulation of a process.
        widgets::dim_heading(ui, t, tl!("Level"));
        for (at, (number, name, looks_at)) in LEVELS.into_iter().enumerate() {
            let is_marked = number == checked.level;
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
            let response = ui.interact(rect, level_id(number), if is_marked { Sense::click() } else { Sense::CLICK });
            response.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, is_marked, diacraft_i18n::text(name)));
            paint_level(ui, t, &response, is_marked, diacraft_i18n::text(name));
            self.note(format!("simulation.level.{number}"), rect, true);
            if response.has_focus() {
                // The arrow keys are the group's here, and do not move the keyboard to another control.
                let keep = EventFilter { horizontal_arrows: true, vertical_arrows: true, ..EventFilter::default() };
                ui.memory_mut(|m| m.set_focus_lock_filter(response.id, keep));
                chosen = arrow(ui).and_then(|step| neighbour(at, step)).or(chosen);
            }
            if response.screen_tip(diacraft_i18n::text(looks_at)).clicked() {
                chosen = Some(number);
            }
        }
        if let Some(number) = chosen {
            ui.memory_mut(|m| m.request_focus(level_id(number)));
            self.choose_simulation_level(checked, number);
        }
    }

    /// Writes the level to the scenario, which is one undo step. A drawing without a scenario has nowhere to keep it: the window does then.
    fn choose_simulation_level(&mut self, checked: &Checked, number: u8) {
        if number == checked.level {
            return;
        }
        match &checked.scenario {
            Some(scenario) => {
                self.ui.simulation.level = None;
                self.execute_or_say("simulation.scenario_set", &json!({"scenario": scenario.id, "level": number}));
            }
            None => self.ui.simulation.level = Some(number),
        }
    }
}

/// The level of that number. A number that names none is the first.
pub(super) fn level_of(number: u8) -> Level {
    match number {
        3 => Level::Resources,
        2 => Level::Time,
        _ => Level::Validation,
    }
}

/// The number of a level.
pub(super) fn number_of(level: Level) -> u8 {
    match level {
        Level::Validation => 1,
        Level::Time => 2,
        Level::Resources => 3,
    }
}

/// The name of a level, as the catalogue keys it.
pub(super) fn name_of(level: Level) -> &'static str {
    let number = number_of(level);
    LEVELS.iter().find(|(other, ..)| *other == number).map_or("", |&(_, name, _)| name)
}

fn level_id(number: u8) -> Id {
    Id::unique(("simulation.level", number))
}

/// The step that an arrow key pressed asks for: forward or back.
fn arrow(ui: &Ui) -> Option<bool> {
    ui.input_mut(|i| {
        let mut pressed = |key: Key| i.consume_key(Modifiers::NONE, key);
        if pressed(Key::ArrowDown) || pressed(Key::ArrowRight) {
            return Some(true);
        }
        (pressed(Key::ArrowUp) || pressed(Key::ArrowLeft)).then_some(false)
    })
}

/// The number of the level beside the one at `at`. After the last comes the first.
fn neighbour(at: usize, is_forward: bool) -> Option<u8> {
    let step = if is_forward { 1 } else { LEVELS.len() - 1 };
    LEVELS.get((at + step) % LEVELS.len()).map(|(number, ..)| *number)
}

fn paint_level(ui: &Ui, t: &Tokens, response: &egui::Response, is_marked: bool, name: &str) {
    let (rect, painter) = (response.rect, ui.painter());
    if response.hovered() {
        painter.rect_filled(rect, CornerRadius::same(3), t.hover);
    }
    if response.has_focus() {
        painter.rect_stroke(rect.shrink(0.5), CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
    }
    let centre = egui::pos2(rect.left() + 11.0, rect.center().y);
    painter.circle(centre, 7.0, t.input_fill, Stroke::new(1.0, t.input_border));
    if is_marked {
        painter.circle_filled(centre, 3.5, t.accent);
    }
    let place = egui::pos2(rect.left() + 26.0, rect.center().y);
    painter.text(place, egui::Align2::LEFT_CENTER, name, theme::font(size::LABEL), label_colour(t, true));
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/simulation/level_choice/tests.rs"]
mod tests;
