//! What a row of the values is made of: the words over an editor, a box with its unit, a list of words and the line that says where a value comes from, with Clear.

use diacraft_i18n::tl;
use egui::{Label, RichText, Ui};
use serde_json::Value;

use super::numbers::{json_of, read, show};
use super::{Common, Key, Shown, Source};
use crate::app::DiacraftApp;
use crate::features::comments::text_button;
use crate::panes::{BoxLook, BoxRow, Field, Target};
use crate::window::theme::{self, Tokens, size};

/// The most room for a drop-down list.
const LIST_W: f32 = 170.0;
/// The most height of an open list, which shows every kind of a time at once, and the most of the window's height that it takes.
const OPEN_LIST_H: f32 = 420.0;
const OPEN_LIST_SHARE: f32 = 0.6;

/// A box for a number.
pub(super) struct NumberBox<'a> {
    /// The name of the field, which `ui.elements` has too.
    pub name: &'a str,
    /// What a screen reader says of the box: the label, the value with its unit and where it comes from.
    pub said: String,
    /// What the box shows while nothing is typed in it.
    pub text: String,
    pub unit: &'a str,
    pub hint: Option<&'a str>,
    pub page: u32,
    pub ids: &'a [u32],
}

/// A drop-down list of words.
pub(super) struct WordList<'a> {
    pub name: &'a str,
    /// What a screen reader says of the list.
    pub said: &'a str,
    pub shown: &'a str,
    /// The end of each choice's name in `ui.elements` and its words.
    pub choices: Vec<(String, String)>,
    pub marked: Option<usize>,
}

impl DiacraftApp {
    /// The row of a number: how many cases come, a probability or a fixed cost.
    pub(in crate::features::simulation) fn value_number_row(&mut self, ui: &mut Ui, t: &Tokens, shown: &Shown, key: Key) {
        let common = shown.common(key);
        let label = key.label(shown.is_wait());
        let format = self.simulation_numbers();
        let times = if key == Key::Probability { 100.0 } else { 1.0 };
        let text = common.value.as_ref().and_then(Value::as_f64).map(|number| show(&format, number * times)).unwrap_or_default();
        let unit = match key {
            Key::Probability => "%",
            Key::Cost => shown.currency.as_str(),
            _ => "",
        };
        let source = source_words(shown, key, &common);
        let name = format!("simulation.value.{}", key.word());
        label_of_row(ui, t, label);
        let hint = common.differs.then(|| tl!("Different values"));
        let (page, ids) = (shown.asked.page, shown.asked.ids.as_slice());
        let number_box = NumberBox { name: &name, said: said(label, &text, unit, &source), text, unit, hint, page, ids };
        self.number_box(ui, t, number_box);
        if self.source_line(ui, t, &name, &source, shown.can_clear(key)) {
            self.clear_value(key, page, ids);
        }
    }

    /// A number typed in a box, written to the shapes `ids`: an emptied box takes the scenario's own value out, and a probability is typed in percent.
    pub(super) fn send_number_typed(&mut self, key: Key, at: (u32, &[u32]), text: &str, field: &str) {
        let (page, ids) = at;
        let format = self.simulation_numbers();
        let value = match text.trim() {
            "" => Value::Null,
            _ => match read(&format, text) {
                Some(number) if key == Key::Probability => json_of(number / 100.0),
                Some(number) => json_of(number),
                None => {
                    let selected = self.ui.edit.selection().to_vec();
                    self.refuse_number(field, text, page, &selected);
                    return;
                }
            },
        };
        match self.write_value(key, value, page, ids) {
            Ok(()) => {
                self.ui.simulation.drafts.refused = None;
                self.field_accepted();
            }
            Err(why) => {
                // The refusal stays while what was selected stays: the box of a way out of a gateway writes to its flow.
                let selected = self.ui.edit.selection().to_vec();
                self.field_refused(field, why, page, &selected);
                self.ui.simulation.drafts.refused = Some((field.to_owned(), text.to_owned()));
            }
        }
    }

    /// A box for a number with its unit after it. A text that was refused stays in the box until it is typed over, or Escape gives the old value back.
    pub(super) fn number_box(&mut self, ui: &mut Ui, t: &Tokens, number: NumberBox<'_>) {
        let NumberBox { name, said, text, unit, hint, page, ids } = number;
        let refused = self.ui.simulation.drafts.refused.as_ref().filter(|(field, _)| field == name);
        let shown = refused.map_or(text, |(_, typed)| typed.clone());
        let unit_width = if unit.is_empty() {
            0.0
        } else {
            let galley = ui.painter().layout_no_wrap(unit.to_owned(), theme::font(size::LABEL), t.text);
            galley.size().x + ui.spacing().item_spacing.x + 4.0
        };
        let field = Field { label: &said, name, shown: Some(shown), enabled: true, why_not: None, target: Some(Target { page, ids }) };
        let look = BoxLook { stacked: true, hint, ..BoxLook::LINE };
        self.pane_box_then(ui, t, BoxRow { field, tip: None, look, room: unit_width }, |app, ui, out| {
            if !unit.is_empty() {
                ui.label(RichText::new(unit).font(theme::font(size::LABEL)).color(t.text_dim));
            }
            if (out.has_focus() || out.lost_focus()) && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                app.ui.simulation.drafts.refused = None;
                app.field_accepted();
            }
        });
    }

    /// Says under the box `field` that `text` is no number, and keeps the text in it.
    pub(super) fn refuse_number(&mut self, field: &str, text: &str, page: u32, ids: &[u32]) {
        // i18n: What a person typed in a box for a number is not one.
        self.field_refused(field, tl!("That is not a number.").to_owned(), page, ids);
        self.ui.simulation.drafts.refused = Some((field.to_owned(), text.to_owned()));
    }

    /// The line that says where a value comes from, with Clear where there is something of this scenario to take back. → whether Clear was pressed.
    pub(in crate::features::simulation) fn source_line(&mut self, ui: &mut Ui, t: &Tokens, name: &str, source: &str, can_clear: bool) -> bool {
        let mut pressed = false;
        ui.horizontal_wrapped(|ui| {
            ui.add(Label::new(RichText::new(source).font(theme::font(size::LABEL - 1.0)).color(t.text_dim)).wrap());
            if can_clear {
                // i18n: A button under a value of a simulation: takes the value of this scenario out.
                let button = text_button(ui, t, tl!("Clear"), true);
                self.note(format!("{name}.clear"), button.rect, true);
                pressed = button.clicked();
            }
        });
        pressed
    }

    /// A drop-down list of words, with the refusal of the last choice under it. → the place of the choice made.
    pub(super) fn word_list(&mut self, ui: &mut Ui, t: &Tokens, list: WordList<'_>) -> Option<usize> {
        let WordList { name, said, shown, choices, marked } = list;
        let mut chosen = None;
        let width = (ui.available_width() - 6.0).min(LIST_W);
        let height = (ui.ctx().content_rect().height() * OPEN_LIST_SHARE).min(OPEN_LIST_H);
        let words_shown = RichText::new(shown).font(theme::font(size::LABEL)).color(t.text);
        let combo = egui::ComboBox::from_id_salt(name).selected_text(words_shown).width(width).height(height);
        let out = combo.show_ui(ui, |ui| {
            for (at, (end, words)) in choices.iter().enumerate() {
                let choice = ui.selectable_label(marked == Some(at), words);
                self.note(format!("{name}.{end}"), choice.rect, true);
                if choice.clicked() {
                    chosen = Some(at);
                }
            }
        });
        let response = out.response;
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, said));
        self.note(name.to_owned(), response.rect, true);
        self.note_shown(name, shown);
        if let Some(refusal) = self.pane_field_refusal(name).map(str::to_owned) {
            ui.add(Label::new(RichText::new(refusal).font(theme::font(size::LABEL - 1.0)).color(t.notice_text)).wrap());
        }
        chosen
    }
}

/// "label, value unit, source", leaving out what is empty.
pub(super) fn said(label: &str, value: &str, unit: &str, source: &str) -> String {
    let value =
        if value.is_empty() { String::new() } else { [value, unit].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" ") };
    [label, &value, source].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(", ")
}

/// The words over an editor.
pub(in crate::features::simulation) fn label_of_row(ui: &mut Ui, t: &Tokens, words: &str) {
    ui.add_space(4.0);
    ui.add(Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text)).wrap());
}

/// Where the value of `key` comes from, or what holds without one.
pub(super) fn source_words(shown: &Shown, key: Key, common: &Common) -> String {
    if common.unusable.is_some() {
        // i18n: A value of a simulation that is there and cannot be used.
        return tl!("not used").to_owned();
    }
    match common.from {
        // i18n: A value of a simulation is set in the scenario that is chosen.
        Source::Scenario => tl!("from this scenario").to_owned(),
        Source::Inherited => match &shown.inherited_from {
            // i18n: A value of a simulation comes from another scenario. {name} is that scenario's name.
            Some(name) => tl!("from {name}").replace("{name}", name),
            // i18n: A value of a simulation comes from a scenario that the chosen one takes its values over from.
            None => tl!("from a scenario this one inherits").to_owned(),
        },
        // i18n: A value of a simulation is what the shape itself holds.
        Source::Shape => tl!("from the shape").to_owned(),
        // i18n: The shapes selected take a value of a simulation from different places.
        Source::Several => tl!("from several sources").to_owned(),
        Source::Default => without_one(shown, key).to_owned(),
    }
}

/// What holds where no value of `key` is given.
fn without_one(shown: &Shown, key: Key) -> &'static str {
    // With a gateway selected, the probabilities shown are those of its flows.
    let is_flow = shown.gateway.is_some() || shown.items.iter().all(|item| item.kind == "sequence_flow");
    match key {
        // i18n: No number of cases is given, and an interval between them is: cases keep coming.
        Key::Arrivals if shown.common(Key::Interval).value.is_some() => tl!("not set: tokens keep coming"),
        // i18n: No number of cases is given, so none come in.
        Key::Arrivals => tl!("not set: no tokens"),
        // i18n: No share is given for a way out of a gateway: it takes an equal part of what the others leave.
        Key::Probability if is_flow => tl!("not set: shares what is left"),
        // i18n: No time between cases is given, so all of them come at once.
        Key::Interval if !shown.is_wait() => tl!("not set: all at the start"),
        // i18n: An intermediate event without a time is passed without waiting.
        Key::Interval => tl!("not set: passes at once"),
        // i18n: A task needs no person and no tool unless one is named.
        Key::Needs => tl!("not set: nobody"),
        // i18n: No number is given: zero holds.
        _ => tl!("not set: 0"),
    }
}
