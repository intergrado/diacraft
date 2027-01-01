//! The drop dialogs of the Schedule stencils: **Calendar** for the calendars and the events of Calendar Shapes, **Gantt Chart** for the Gantt Chart frame and
//! **Timeline** for the timelines, milestones and intervals of Timeline Shapes. DiaCraft's own dialogs: their fields are the options the schedule commands take, filled with what the shape holds
//! (`diacraft_engine::schedule::settings`), and nothing more.
//!
//! A person's drop builds the shape with its defaults (the drop's own undo step) and opens the dialog; **OK sends one command** (`calendar.configure`, `gantt.chart` or
//! `timeline.configure`), which builds again in one more undo step, and a refusal stays in the dialog in the engine's words. **Cancel** and Escape keep the shape as the drop built it and record
//! nothing. The menu rows Configure..., Options..., Configure Timeline... and Change Date/Time Formats... open the same dialog. A program uses the commands and never sees the dialog.

mod field;

use field::Field;

use egui::{Context, Id, RichText, Ui, vec2};
use serde_json::{Map, Value, json};

use diacraft_i18n::{context_text, filled, n_, nc_, tl};

use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::panes::measure::{read_number, regional};
use crate::window::i18n::MONTHS;
use crate::window::theme::{self, Tokens, size};

const WEEKDAYS: [&str; 7] = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];
const WEEKDAY_NAMES: [&str; 7] = [n_!("Monday"), n_!("Tuesday"), n_!("Wednesday"), n_!("Thursday"), n_!("Friday"), n_!("Saturday"), n_!("Sunday")];

// The days as the working days' check boxes name them, short.
const WEEKDAY_SHORT: [&str; 7] = [
    nc_!("dialog.schedule", "Mon"),
    nc_!("dialog.schedule", "Tue"),
    nc_!("dialog.schedule", "Wed"),
    nc_!("dialog.schedule", "Thu"),
    nc_!("dialog.schedule", "Fri"),
    nc_!("dialog.schedule", "Sat"),
    nc_!("dialog.schedule", "Sun"),
];
const LANGUAGES: [&str; 7] = ["English", "Deutsch", "Español", "Français", "Italiano", "Nederlands", "Português"];

const MINOR: [&str; 4] = ["days", "weeks", "months", "years"];
const MINOR_SHOWN: [&str; 4] = [n_!("Days"), n_!("Weeks"), n_!("Months"), n_!("Years")];
const DURATION: [&str; 2] = ["days", "weeks"];
const DURATION_SHOWN: [&str; 2] = [n_!("Days"), n_!("Weeks")];

const SCALE: [&str; 5] = ["days", "weeks", "months", "quarters", "years"];
const SCALE_SHOWN: [&str; 5] = [n_!("Days"), n_!("Weeks"), n_!("Months"), n_!("Quarters"), n_!("Years")];

/// The forms that a timeline shows its dates in, as `timeline.configure` takes them, and what each shows of 28 November 2026. The dates of a timeline are in English, in the dialog too.
const DATE_FORM: [&str; 18] = [
    "d MMM yyyy",
    "M/d/yyyy",
    "dddd, MMMM d, yyyy",
    "MMMM d, yyyy",
    "M/d/yy",
    "yyyy-MM-dd",
    "d-MMM-yy",
    "M.d.yyyy",
    "MMM. d, yy",
    "d MMMM yyyy",
    "MMMM yy",
    "MMM-yy",
    "M/d/yyyy h:mm am/pm",
    "M/d/yyyy h:mm:ss am/pm",
    "h:mm am/pm",
    "h:mm:ss am/pm",
    "HH:mm",
    "HH:mm:ss",
];
const DATE_FORM_SHOWN: [&str; 18] = [
    "28 Nov 2026",
    "11/28/2026",
    "Saturday, November 28, 2026",
    "November 28, 2026",
    "11/28/26",
    "2026-11-28",
    "28-Nov-26",
    "11.28.2026",
    "Nov. 28, 26",
    "28 November 2026",
    "November 26",
    "Nov-26",
    "11/28/2026 12:00 AM",
    "11/28/2026 12:00:00 AM",
    "12:00 AM",
    "12:00:00 AM",
    "00:00",
    "00:00:00",
];

/// The dialog while it is open.
#[derive(Clone, Debug)]
pub(crate) struct ScheduleDialog {
    page: u32,
    id: u32,
    /// The command OK sends.
    command: String,
    /// The shape's kind, which the title says.
    kind: String,
    fields: Vec<Field>,
    /// The engine's words for a refused OK.
    error: Option<String>,
}

impl ScheduleDialog {
    /// The params of the command OK sends.
    fn params(&self) -> Value {
        let mut map = Map::new();
        map.insert("id".to_owned(), json!(self.id));
        map.insert("page".to_owned(), json!(self.page));
        for field in &self.fields {
            if let Some(value) = field.param() {
                map.insert(field.key().to_owned(), value);
            }
        }
        Value::Object(map)
    }
}

impl DiacraftApp {
    /// The dialog's state for the window state and tests: `null` when it is closed, else the command, the kind and the params OK would send.
    pub(crate) fn schedule_dialog_state(&self) -> Value {
        let Some(d) = &self.ui.schedule_dialog else { return Value::Null };
        json!({"id": d.id, "command": d.command, "kind": d.kind, "params": d.params(), "error": d.error})
    }

    /// Opens the dialog of the schedule shape `id` of `page` (the openers of `dialogs::drop::OWN`): the Calendar, Gantt Chart or Timeline dialog by its master. A shape no schedule command works
    /// on opens nothing.
    pub(crate) fn open_schedule_dialog(&mut self, page: u32, id: u32) {
        let Some(doc) = self.session.document() else { return };
        let Some(settings) = diacraft_engine::schedule::settings(doc, page, id, self.session.local_now().as_ref()) else {
            self.set_notice(tl!("This shape has no calendar, chart or timeline settings."));
            return;
        };
        let command = text(&settings, "command");
        let kind = text(&settings, "kind");
        let params = settings.get("params").cloned().unwrap_or(Value::Null);
        let target = params.get("id").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()).unwrap_or(id);
        let fields = match command.as_str() {
            "gantt.chart" => gantt_fields(&params),
            "timeline.configure" => timeline_fields(&kind, &params),
            _ => calendar_fields(&kind, &params),
        };
        self.ui.schedule_dialog = Some(ScheduleDialog { page, id: target, command, kind, fields, error: None });
    }

    pub(crate) fn close_schedule_dialog(&mut self) {
        self.ui.schedule_dialog = None;
    }

    /// OK: one command with the fields; a refusal stays in the dialog. A number box that holds no number is refused here: left out of the command, it would be a
    /// value the person never saw sent.
    fn apply_schedule_dialog(&mut self) {
        if let Some(dialog) = self.ui.schedule_dialog.as_mut()
            && let Some(label) = dialog.fields.iter().find_map(Field::not_a_number)
        {
            dialog.error = Some(filled(tl!("{label}: type a number, or leave the box empty."), &[("label", diacraft_i18n::text(label))]));
            return;
        }
        let Some((command, params)) = self.ui.schedule_dialog.as_ref().map(|d| (d.command.clone(), d.params())) else { return };
        match self.execute(&command, &params) {
            Ok(_) => self.close_schedule_dialog(),
            Err(e) => {
                if let Some(d) = self.ui.schedule_dialog.as_mut() {
                    d.error = Some(refusal_words(&e));
                }
            }
        }
    }

    pub(crate) fn schedule_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.schedule_dialog.take() else { return };
        let screen = crate::dialog_room(ctx);
        let width = (screen.width() - 60.0).clamp(280.0, 440.0);
        let (mut ok, mut cancel) = (false, false);
        if crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open) {
            ok = true;
        }
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = crate::modal(ctx, Id::unique("schedule_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            crate::window::widgets::dialog_title(ui, &t, title(&dialog.kind));
            ui.add_space(6.0);
            for (at, field) in dialog.fields.iter_mut().enumerate() {
                field_row(ui, &t, at, field, &mut seen);
            }
            if let Some(error) = &dialog.error {
                ui.add_space(4.0);
                let said = ui.add(egui::Label::new(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("schedule.error".to_owned(), said.rect, true));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "schedule", None);
                for (label, key, is_ok) in [(tl!("OK"), "schedule.ok", true), (tl!("Cancel"), "schedule.cancel", false)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if is_ok { ok = true } else { cancel = true }
                    }
                }
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if crate::window::widgets::take_escape(ctx, self.ui.menu_was_open) {
            cancel = true;
        }
        self.ui.schedule_dialog = Some(dialog);
        if cancel {
            self.close_schedule_dialog();
        } else if ok {
            self.apply_schedule_dialog();
        }
    }
}

/// The number a box holds, when it holds a finite one.
fn number(value: &str) -> Option<f64> {
    read_number(value)
}

fn text(params: &Value, key: &str) -> String {
    match params.get(key) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    }
}

fn choice(params: &Value, key: &'static str, label: &'static str, words: &'static [&'static str], shown: &'static [&'static str]) -> Field {
    let held = text(params, key).to_ascii_lowercase();
    let at = words.iter().position(|w| w.eq_ignore_ascii_case(&held)).unwrap_or(0);
    Field::Choice { key, label, words, shown, at, number: false }
}

/// The fields of the Calendar dialog for a shape of `kind`.
fn calendar_fields(kind: &str, p: &Value) -> Vec<Field> {
    let t = |key: &'static str, label: &'static str| Field::Text { key, label, value: text(p, key) };
    let mut out = Vec::new();
    match kind {
        "month" | "thumbnail-month" => {
            let month = p.get("month").and_then(Value::as_u64).unwrap_or(1).clamp(1, 12);
            out.push(Field::Choice {
                key: "month",
                label: n_!("Month"),
                words: &MONTHS,
                shown: &MONTHS,
                at: usize::try_from(month - 1).unwrap_or(0),
                number: true,
            });
            out.push(Field::Number { key: "year", label: n_!("Year"), value: regional(text(p, "year")) });
        }
        "year" => out.push(Field::Number { key: "year", label: n_!("Year"), value: regional(text(p, "year")) }),
        // i18n: YYYY-MM-DD is what the box reads; keep these letters.
        "day" => out.push(t("date", n_!("Date (YYYY-MM-DD)"))),
        "appointment" => {
            out.push(t("subject", n_!("Subject")));
            out.push(t("location", nc_!("dialog.schedule", "Location")));
            out.push(t("date", n_!("Date (YYYY-MM-DD)")));
            // i18n: hh:mm is what the box reads; keep these letters.
            out.push(t("start_time", n_!("Starts at (hh:mm)")));
            // i18n: hh:mm is what the box reads; keep these letters.
            out.push(t("end_time", n_!("Ends at (hh:mm)")));
            return out;
        }
        "multi-day-event" => {
            out.push(t("subject", n_!("Subject")));
            out.push(t("location", nc_!("dialog.schedule", "Location")));
            // i18n: YYYY-MM-DD is what the box reads; keep these letters.
            out.push(t("start", n_!("First day (YYYY-MM-DD)")));
            // i18n: YYYY-MM-DD is what the box reads; keep these letters.
            out.push(t("end", n_!("Last day (YYYY-MM-DD)")));
            return out;
        }
        _ => {
            out.push(t("start", n_!("First day (YYYY-MM-DD)")));
            if kind == "multiple-week" {
                out.push(t("end", n_!("Last day (YYYY-MM-DD)")));
            }
        }
    }
    if kind != "day" {
        out.push(choice(p, "first_weekday", n_!("Weeks begin on"), &WEEKDAYS, &WEEKDAY_NAMES));
    }
    if p.get("language").is_some() {
        out.push(choice(p, "language", n_!("Language of the names"), &LANGUAGES, &LANGUAGES));
    }
    if let Some(on) = p.get("shade_weekends").and_then(Value::as_bool) {
        out.push(Field::Check { key: "shade_weekends", label: n_!("Shade weekends"), on });
    }
    if let Some(on) = p.get("title").and_then(Value::as_bool) {
        out.push(Field::Check { key: "title", label: n_!("Show the title"), on });
    }
    out
}

/// The fields of the Gantt Chart dialog.
fn gantt_fields(p: &Value) -> Vec<Field> {
    let held: Vec<String> =
        p.get("working_days").and_then(Value::as_array).map(|a| a.iter().filter_map(|d| d.as_str().map(str::to_owned)).collect()).unwrap_or_default();
    let mut on = [false; 7];
    for (k, day) in WEEKDAYS.iter().enumerate() {
        if let Some(slot) = on.get_mut(k) {
            *slot = held.iter().any(|h| h == day);
        }
    }
    vec![
        Field::Number { key: "tasks", label: n_!("Tasks"), value: regional(text(p, "tasks")) },
        // i18n: YYYY-MM-DD is what the box reads; keep these letters.
        Field::Text { key: "start", label: n_!("Timescale starts (YYYY-MM-DD)"), value: text(p, "start") },
        // i18n: YYYY-MM-DD is what the box reads; keep these letters.
        Field::Text { key: "finish", label: n_!("Timescale ends before (YYYY-MM-DD)"), value: text(p, "finish") },
        Field::Days { key: "working_days", label: n_!("Working days"), on },
        Field::Number { key: "day_start", label: n_!("Working day starts (hour)"), value: regional(text(p, "day_start")) },
        Field::Number { key: "day_end", label: n_!("Working day ends (hour)"), value: regional(text(p, "day_end")) },
        choice(p, "minor", n_!("Lower timescale row"), &MINOR, &MINOR_SHOWN),
        choice(p, "major", n_!("Upper timescale row"), &MINOR, &MINOR_SHOWN),
        choice(p, "duration", n_!("Durations in"), &DURATION, &DURATION_SHOWN),
    ]
}

/// The fields of the Timeline dialog for a shape of `kind`.
fn timeline_fields(kind: &str, p: &Value) -> Vec<Field> {
    let t = |key: &'static str, label: &'static str| Field::Text { key, label, value: text(p, key) };
    match kind {
        "timeline" => {
            let fiscal = p.get("fiscal_start").and_then(Value::as_u64).unwrap_or(1).clamp(1, 12);
            vec![
                // i18n: YYYY-MM-DD is what the box reads; keep these letters.
                t("start", n_!("Starts (YYYY-MM-DD)")),
                // i18n: YYYY-MM-DD is what the box reads; keep these letters.
                t("finish", n_!("Finishes (YYYY-MM-DD)")),
                choice(p, "scale", n_!("Marks every"), &SCALE, &SCALE_SHOWN),
                choice(p, "first_weekday", n_!("Weeks begin on"), &WEEKDAYS, &WEEKDAY_NAMES),
                Field::Choice {
                    key: "fiscal_start",
                    label: n_!("Fiscal year begins in"),
                    words: &MONTHS,
                    shown: &MONTHS,
                    at: usize::try_from(fiscal - 1).unwrap_or(0),
                    number: true,
                },
                choice(p, "date_format", n_!("Show dates as"), &DATE_FORM, &DATE_FORM_SHOWN),
            ]
        }
        "interval" => vec![t("start", n_!("Starts (YYYY-MM-DD)")), t("finish", n_!("Finishes (YYYY-MM-DD)")), t("description", n_!("Description"))],
        _ => vec![t("start", n_!("Date (YYYY-MM-DD)")), t("description", n_!("Description"))],
    }
}

/// The dialog's title for the shape's kind.
fn title(kind: &str) -> &'static str {
    match kind {
        "gantt_chart" => tl!("Gantt Chart"),
        "timeline" => tl!("Timeline"),
        "milestone" => tl!("Milestone"),
        "interval" => tl!("Interval"),
        "appointment" => tl!("Appointment"),
        "multi-day-event" => tl!("Multi-day Event"),
        _ => tl!("Calendar"),
    }
}

/// A word of a list as shown. The languages of a calendar's names are each in their own words, and the dates of a timeline are what it shows.
fn shown_word<'a>(key: &str, word: &'a str) -> &'a str {
    if matches!(key, "schedule.language" | "schedule.date_format") { word } else { diacraft_i18n::text(word) }
}

/// One field: its label and its control, named `schedule.<key>` for tests and for a person who cannot see it.
fn field_row(ui: &mut Ui, t: &Tokens, at: usize, field: &mut Field, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let key = format!("schedule.{}", field.key());
    ui.horizontal(|ui| {
        let label_of = |field: &Field| match field {
            Field::Text { label, .. }
            | Field::Number { label, .. }
            | Field::Choice { label, .. }
            | Field::Check { label, .. }
            | Field::Days { label, .. } => *label,
        };
        let label = context_text("dialog.schedule", label_of(field));
        match field {
            Field::Text { value, .. } | Field::Number { value, .. } => {
                let caption = ui.label(RichText::new(label).font(theme::font(size::LABEL)).color(t.text));
                ui.add_space((200.0 - caption.rect.width()).max(4.0));
                let edit = ui
                    .add(egui::TextEdit::singleline(value).desired_width(160.0).char_limit(200).font(theme::font(size::LABEL)))
                    .labelled_by(caption.id);
                seen.push((key, edit.rect, true));
            }
            Field::Choice { shown, at: chosen, .. } => {
                let caption = ui.label(RichText::new(label).font(theme::font(size::LABEL)).color(t.text));
                ui.add_space((200.0 - caption.rect.width()).max(4.0));
                let now = shown.get(*chosen).copied().map_or("", |word| shown_word(&key, word));
                let combo = egui::ComboBox::from_id_salt(("schedule_choice", at))
                    .selected_text(RichText::new(now).font(theme::font(size::LABEL)))
                    .width(160.0);
                let out = combo.show_ui(ui, |ui| {
                    for (k, word) in shown.iter().enumerate() {
                        let resp = ui.selectable_label(k == *chosen, shown_word(&key, word));
                        seen.push((format!("{key}.item.{k}"), resp.rect, true));
                        if resp.clicked() {
                            *chosen = k;
                        }
                    }
                });
                out.response.widget_info(|| egui::WidgetInfo {
                    current_text_value: Some(now.to_owned()),
                    ..egui::WidgetInfo::labeled(egui::Role::ComboBox, true, label)
                });
                seen.push((key, out.response.rect, true));
            }
            Field::Check { on, .. } => {
                let b = ui.checkbox(on, RichText::new(label).font(theme::font(size::LABEL)));
                seen.push((key, b.rect, true));
            }
            Field::Days { on, .. } => {
                let caption = ui.label(RichText::new(label).font(theme::font(size::LABEL)).color(t.text));
                ui.add_space(4.0);
                for (k, day) in WEEKDAY_SHORT.iter().enumerate() {
                    if let Some(slot) = on.get_mut(k) {
                        let b = ui.checkbox(slot, RichText::new(context_text("dialog.schedule", day)).font(theme::font(size::LABEL)));
                        seen.push((format!("{key}.{}", WEEKDAYS.get(k).copied().unwrap_or("")), b.rect, true));
                    }
                }
                seen.push((key, caption.rect, true));
            }
        }
    });
    ui.add_space(2.0);
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/dialogs/schedule/tests.rs"]
mod tests;
