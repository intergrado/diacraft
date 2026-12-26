//! The editor of a time: its kind, only the numbers that kind takes, its unit and the time on average. Nothing is written until all the numbers of a
//! kind are there.

use diacraft_i18n::{Format, tl, tn};
use egui::{Label, RichText, Ui};
use serde_json::{Value, json};

use super::distribution::{self, CONSTANT, Draft, KINDS, Kind, USER, about, number_label, unit_name};
use super::numbers::{read, show};
use super::points_card::PointsCard;
use super::row::{NumberBox, WordList, label_of_row, said, source_words};
use super::{Common, Key, Shown};
use crate::app::DiacraftApp;
use crate::features::comments::text_button;
use crate::window::theme::{self, Tokens, size};

/// What the editor of one time is drawn from.
struct Editing<'a> {
    shown: &'a Shown,
    common: Common,
    draft: Draft,
    /// The shapes differ and nothing has been chosen yet.
    differs: bool,
    /// `simulation.value.time` or `.interval`.
    prefix: String,
    source: String,
}

impl DiacraftApp {
    /// The editor of the time `key`.
    pub(in crate::features::simulation) fn time_editor(&mut self, ui: &mut Ui, t: &Tokens, shown: &Shown, key: Key) {
        let common = shown.common(key);
        let is_drafted = self.ui.simulation.drafts.time.as_ref().is_some_and(|draft| draft.is_of(shown.asked.page, &shown.asked.ids, key));
        let draft = self.time_draft(shown, key);
        let editing = Editing {
            shown,
            differs: common.differs && !is_drafted,
            source: source_words(shown, key, &common),
            prefix: format!("simulation.value.{}", key.word()),
            common,
            draft,
        };
        label_of_row(ui, t, key.label(shown.is_wait()));
        self.time_kind_list(ui, t, &editing);
        if editing.draft.kind == USER {
            self.time_points_row(ui, t, &editing);
        } else {
            self.time_boxes(ui, t, &editing);
        }
        self.time_unit_list(ui, t, &editing);
        self.time_words(ui, t, &editing, is_drafted);
    }

    /// The draft of the time under way, or else of the value held.
    fn time_draft(&self, shown: &Shown, key: Key) -> Draft {
        let (page, ids) = (shown.asked.page, shown.asked.ids.as_slice());
        let under_way = self.ui.simulation.drafts.time.as_ref().filter(|draft| draft.is_of(page, ids, key));
        under_way.cloned().unwrap_or_else(|| Draft::of(shown.common(key).value.as_ref(), (page, ids), key, &shown.time_unit))
    }

    fn time_kind_list(&mut self, ui: &mut Ui, t: &Tokens, editing: &Editing<'_>) {
        let marked = (!editing.differs).then(|| KINDS.iter().position(|kind| kind.word == editing.draft.kind)).flatten();
        // i18n: The shapes selected do not have the same value.
        let different = tl!("Different values");
        let words = marked.and_then(|at| KINDS.get(at)).map_or(different, |kind| diacraft_i18n::context_text("simulation.value", kind.name));
        // i18n: What a screen reader says of the list of ways to draw a time. {value} is the way chosen.
        let spoken = tl!("Kind of time, {value}").replace("{value}", words);
        let choices =
            KINDS.iter().map(|kind| (kind.word.to_owned(), diacraft_i18n::context_text("simulation.value", kind.name).to_owned())).collect();
        let name = format!("{}.kind", editing.prefix);
        if let Some(kind) = self.word_list(ui, t, WordList { name: &name, said: &spoken, shown: words, choices, marked }).and_then(|at| KINDS.get(at))
        {
            self.choose_kind(editing, kind, &name);
        }
    }

    fn choose_kind(&mut self, editing: &Editing<'_>, kind: &'static Kind, field: &str) {
        if kind.word == USER {
            self.open_points(editing);
        } else if kind.word != editing.draft.kind || editing.differs {
            let mut draft = editing.draft.clone();
            draft.change_kind(kind);
            self.take_time_draft(draft, field);
        }
    }

    /// Opens the card of the user distribution on the points held, or on none.
    fn open_points(&mut self, editing: &Editing<'_>) {
        let format = self.simulation_numbers();
        let asked = &editing.shown.asked;
        let held = editing.common.value.as_ref().filter(|value| value["distribution"] == USER);
        let at = (self.ui.generation, asked.page, asked.ids.as_slice());
        self.ui.simulation.points = Some(PointsCard::of(held, at, editing.draft.key, &editing.draft.unit, &format));
    }

    /// The number of points of a user distribution, and the button that opens its card.
    fn time_points_row(&mut self, ui: &mut Ui, t: &Tokens, editing: &Editing<'_>) {
        let held = editing.common.value.as_ref();
        let count = held.and_then(|value| value["points"].as_array()).map_or(0, Vec::len);
        let count = u64::try_from(count).unwrap_or(u64::MAX);
        let mut pressed = false;
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(tn!(count, "{n} point.", "{n} points.")).font(theme::font(size::LABEL)).color(t.text));
            // i18n: A button: opens the table of values and shares of a user distribution.
            let button = text_button(ui, t, tl!("Edit Points..."), true);
            self.note(format!("{}.points", editing.prefix), button.rect, true);
            pressed = button.clicked();
        });
        if pressed {
            self.open_points(editing);
        }
    }

    /// A box for each number of the kind. A constant has one box, which takes the label of the row.
    fn time_boxes(&mut self, ui: &mut Ui, t: &Tokens, editing: &Editing<'_>) {
        let format = self.simulation_numbers();
        let row_label = editing.draft.key.label(editing.shown.is_wait());
        let unit = unit_name(&editing.draft.unit);
        for number in distribution::kind_of(editing.draft.kind).map_or(&[][..], |kind| kind.numbers) {
            let text = editing.draft.number(number).filter(|_| !editing.differs).map(|held| show(&format, held)).unwrap_or_default();
            let is_constant = editing.draft.kind == CONSTANT;
            let (label, spoken_unit) = match is_constant {
                true => (row_label.to_owned(), unit),
                false => {
                    let label = number_label(number);
                    ui.add(Label::new(RichText::new(label).font(theme::font(size::LABEL - 1.0)).color(t.text_dim)).wrap());
                    (format!("{row_label}, {label}"), if is_time(number) { unit } else { "" })
                }
            };
            let name = format!("{}.{number}", editing.prefix);
            let spoken = said(&label, &text, spoken_unit, &editing.source);
            let hint = editing.differs.then(|| tl!("Different values"));
            let number_box = NumberBox { name: &name, said: spoken, text, unit: "", hint, page: editing.draft.page, ids: &editing.draft.ids };
            self.number_box(ui, t, number_box);
        }
    }

    fn time_unit_list(&mut self, ui: &mut Ui, t: &Tokens, editing: &Editing<'_>) {
        let marked = distribution::UNITS.iter().position(|unit| *unit == editing.draft.unit);
        let words = unit_name(&editing.draft.unit);
        // i18n: What a screen reader says of the list of units of a time. {value} is the unit chosen.
        let spoken = tl!("Unit of time, {value}").replace("{value}", words);
        let choices = distribution::UNITS.iter().map(|unit| ((*unit).to_owned(), unit_name(unit).to_owned())).collect();
        let name = format!("{}.unit", editing.prefix);
        let chosen = self.word_list(ui, t, WordList { name: &name, said: &spoken, shown: words, choices, marked });
        if let Some(unit) = chosen.and_then(|at| distribution::UNITS.get(at)).filter(|unit| **unit != editing.draft.unit) {
            self.choose_unit(editing, unit, &name);
        }
    }

    fn choose_unit(&mut self, editing: &Editing<'_>, unit: &str, field: &str) {
        let mut draft = editing.draft.clone();
        unit.clone_into(&mut draft.unit);
        if draft.kind != USER {
            self.take_time_draft(draft, field);
        } else if let Some(Value::Object(mut held)) = editing.common.value.clone() {
            held.insert("unit".to_owned(), json!(unit));
            if let Err(why) = self.write_value(draft.key, Value::Object(held), draft.page, &draft.ids) {
                self.field_refused(field, why, draft.page, &draft.ids);
            }
        }
    }

    /// What stands under the editor: that it is not whole, the time on average and where it comes from.
    fn time_words(&mut self, ui: &mut Ui, t: &Tokens, editing: &Editing<'_>, is_drafted: bool) {
        let format = self.simulation_numbers();
        let ink = |words: String| Label::new(RichText::new(words).font(theme::font(size::LABEL - 1.0)).color(t.text_dim)).wrap();
        if is_drafted && editing.draft.kind != USER && editing.draft.value().is_none() {
            // i18n: A time of a simulation whose numbers are not all typed.
            ui.add(ink(tl!("Nothing is written until each number is there.").to_owned()));
        }
        if !editing.differs
            && let Some(words) = average(editing, &format)
        {
            ui.add(ink(words));
        }
        let can_clear = editing.shown.can_clear(editing.draft.key);
        if self.source_line(ui, t, &editing.prefix, &editing.source, can_clear) {
            self.clear_value(editing.draft.key, editing.draft.page, &editing.draft.ids);
        }
    }

    /// Writes the draft when all its numbers are there, and else keeps it. A refusal stands under `field` and the draft stays.
    fn take_time_draft(&mut self, draft: Draft, field: &str) {
        let Some(value) = draft.value() else {
            self.ui.simulation.drafts.time = Some(draft);
            return;
        };
        match self.write_value(draft.key, value, draft.page, &draft.ids) {
            Ok(()) => {
                self.ui.simulation.drafts.time = None;
                self.ui.simulation.drafts.refused = None;
                self.field_accepted();
            }
            Err(why) => {
                self.field_refused(field, why, draft.page, &draft.ids);
                self.ui.simulation.drafts.time = Some(draft);
            }
        }
    }

    /// A number typed in a box of a time: `number` is its word. An emptied box of a constant gives back what stands behind the scenario's value.
    pub(super) fn send_time_typed(&mut self, key: Key, at: (u32, &[u32]), number: &str, text: &str, field: &str) {
        let format = self.simulation_numbers();
        let Some(shown) = self.values_of(at.0, at.1) else { return };
        let mut draft = self.time_draft(&shown, key);
        let value = read(&format, text);
        if value.is_none() && !text.trim().is_empty() {
            self.refuse_number(field, text, draft.page, &draft.ids);
            return;
        }
        if value.is_none() && draft.kind == CONSTANT {
            self.clear_value(key, draft.page, &draft.ids);
            return;
        }
        draft.put(number, value);
        self.ui.simulation.drafts.refused = None;
        self.field_accepted();
        self.take_time_draft(draft, field);
        if self.pane_field_refusal(field).is_some() {
            self.ui.simulation.drafts.refused = Some((field.to_owned(), text.to_owned()));
        }
    }
}

/// Whether the number `number` of a distribution is a time, so that the unit goes with it.
fn is_time(number: &str) -> bool {
    matches!(number, "mean" | "standard_deviation" | "min" | "mode" | "max")
}

/// "On average 12.5 min" for a time whose numbers are all there and are a distribution.
fn average(editing: &Editing<'_>, format: &Format) -> Option<String> {
    let value = if editing.draft.kind == USER { editing.common.value.clone() } else { editing.draft.value() }?;
    let number = about(&value)?;
    let rounded = (number * 100.0).round() / 100.0;
    // i18n: The average of a time that is drawn. {value} is a number and {unit} a unit of time.
    Some(tl!("On average {value} {unit}").replace("{value}", &show(format, rounded)).replace("{unit}", unit_name(&editing.draft.unit)))
}
